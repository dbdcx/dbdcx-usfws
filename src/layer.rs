//! The table functions, each of which reads a layer of layers.rs.

use dbdcx::Error;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::Float64Type;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, Unit, Work, Worker};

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

/// `west,south,east,north` of a bbox in degrees.
fn envelope(bbox: &[Option<f64>]) -> Result<String, Error> {
    match bbox {
        [Some(west), Some(south), Some(east), Some(north)] if west < east && south < north => {
            Ok(format!("{west},{south},{east},{north}"))
        }
        _ => Err(Error::new(
            "bbox must be ARRAY[west, south, east, north] in degrees, west < east and south < north",
        )),
    }
}

fn bbox(call: &Metadata) -> Result<String, Error> {
    let argument = call.constant_argument(0)?;
    let numbers = argument.as_list::<i32>().value(0);
    envelope(&numbers.as_primitive::<Float64Type>().iter().collect::<Vec<_>>())
}

/// The length of the names of the fields up to which a request names them. The rest of the URL needs room as well.
const MAX_FIELDS: usize = 800;

/// The query for the arguments of a call, and the features per page.
fn query(call: &Metadata) -> Result<(Url, u64), Error> {
    let layer = called(call)?;
    let bbox = bbox(call)?;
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
    /// The columns are known, so planning needs no requests, and no arguments: SQL can compute them later, e.g.
    /// `now()` or an array.
    async fn describe_call(call: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(called(call)?.columns))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        cx.yield_work(Work::new(read).constant_state(call.bytes()).produces_output())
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
        let text = |bbox: &[f64]| envelope(&bbox.iter().copied().map(Some).collect::<Vec<_>>());
        assert_eq!(text(&[-90.2, 32.29, -90.17, 33.0]).unwrap(), "-90.2,32.29,-90.17,33");
        for bbox in [
            &[][..],
            &[1.0, 2.0, 3.0],
            &[1.0, 2.0, 3.0, 4.0, 5.0],
            &[3.0, 2.0, 1.0, 4.0],
            &[1.0, 4.0, 3.0, 2.0],
            &[0.0, 0.0, f64::NAN, 1.0],
        ] {
            assert!(text(bbox).is_err(), "{bbox:?}");
        }
        assert!(envelope(&[Some(0.0), Some(0.0), None, Some(1.0)]).is_err());
    }
}
