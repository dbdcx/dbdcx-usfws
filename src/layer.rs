//! The table functions, each of which reads a layer of layers.rs.

use dbdcx::Error;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, TableWork, Unit, Worker};

use crate::features;
use crate::http::Url;
use crate::layers::LAYERS;
use crate::pages::Pages;
use crate::value::{self, Column, Type};

pub struct Layer {
    pub function: &'static str,
    pub url: &'static str,
    /// The field with the ids of the features, which orders the pages
    pub id: &'static str,
    /// Whether the function has the argument max_allowable_offset
    pub simplifies: bool,
    pub columns: &'static [Column],
}

pub struct ReadLayer;

fn called(metadata: &Metadata) -> Result<&'static Layer, Error> {
    let name = metadata.name();
    let layer = LAYERS.iter().find(|layer| layer.function == name);
    layer.ok_or_else(|| Error::new(format!("there is no layer {name}")))
}

/// `west,south,east,north` in degrees.
fn check_bbox(text: &str) -> Result<(), Error> {
    let numbers: Option<Vec<f64>> = text.split(',').map(|part| part.trim().parse().ok()).collect();
    match numbers.as_deref() {
        Some([west, south, east, north]) if west < east && south < north => Ok(()),
        _ => {
            let expected = "'west,south,east,north' in degrees, west < east and south < north";
            Err(Error::new(format!("bbox must be {expected}, not '{text}'")))
        }
    }
}

/// The length of the names of the fields up to which a request names them. The rest of the URL needs room as well.
const MAX_FIELDS: usize = 800;

/// The query for the arguments of a call, and the features per page.
fn query(call: &Metadata) -> Result<(Url, u64), Error> {
    let layer = called(call)?;
    let bbox = call.string_argument(0)?;
    check_bbox(&bbox)?;
    let fields = layer.columns.iter().filter(|(_, kind)| *kind != Type::Geometry);
    let mut fields = fields.map(|(name, _)| *name).collect::<Vec<_>>().join(",");
    // ArcGIS answers 404 if the query of the URL is longer than 2048 bytes
    if fields.len() > MAX_FIELDS {
        fields = "*".into();
    }
    let url = Url::new(format!("{}/query", layer.url))
        .with("f", "geojson")
        .with(
            "where",
            call.optional_string_argument(1)?.unwrap_or_else(|| "1=1".into()),
        )
        .with("geometry", bbox)
        .with("geometryType", "esriGeometryEnvelope")
        .with("spatialRel", "esriSpatialRelIntersects")
        .with("inSR", 4326)
        .with("outSR", 4326)
        .with("outFields", fields)
        .with("orderByFields", layer.id);
    let (url, size) = if layer.simplifies {
        let offset = call.optional_float_argument(2)?.unwrap_or(0.0001);
        if offset < 0.0 {
            return Err(Error::new("max_allowable_offset must be at least 0"));
        }
        let url = url.with("maxAllowableOffset", offset).with("geometryPrecision", 6);
        (url, call.optional_integer_argument(3)?)
    } else {
        (url, call.optional_integer_argument(2)?)
    };
    let size = size.unwrap_or(1000);
    let size = u64::try_from(size)
        .ok()
        .filter(|size| *size > 0)
        .ok_or("page_size must be at least 1")?;
    Ok((url.with("resultRecordCount", size), size))
}

impl Function for ReadLayer {
    /// The columns are known, so planning needs no requests.
    async fn describe_call(call: &Metadata, _: &HostContext) -> Result<Description, Error> {
        query(call)?;
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(called(call)?.columns))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        cx.yield_work(TableWork::new(read).constant_state(call.bytes()).produces_output())
            .await?;
        Ok(())
    }
}

async fn read(call: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let call = Metadata::parse(call.to_vec())?;
    let (url, size) = query(&call)?;
    let pages = Pages::new(worker.host(), url, size);
    features::read(called(&call)?.columns, pages, worker).await?;
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bbox_is_west_south_east_north() {
        assert!(check_bbox("-90.2, 32.29,-90.17,32.31").is_ok());
        for text in ["", "1,2,3", "1,2,3,4,5", "3,2,1,4", "1,4,3,2", "a,b,c,d", "0,0,NaN,1"] {
            assert!(check_bbox(text).is_err(), "{text}");
        }
    }
}
