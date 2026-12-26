# usfws

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The wetlands of the United States and the critical habitats of its threatened and endangered species, from the Fish and Wildlife Service.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`usfws_critical_habitat_final_critical_habitat_features`](#usfws_critical_habitat_final_critical_habitat_features) | Final Critical Habitat Features |
| [`usfws_critical_habitat_proposed_critical_habitat_features`](#usfws_critical_habitat_proposed_critical_habitat_features) | Proposed Critical Habitat Features |
| [`usfws_wetlands`](#usfws_wetlands) | National Wetlands Inventory |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"where" => …`.

Geometries are WKT. SQL casts them: `geometry::geography`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origins `https://services.arcgis.com` and `https://fwspublicservices.wim.usgs.gov`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### usfws_critical_habitat_final_critical_habitat_features

`usfws_critical_habitat_final_critical_habitat_features(bbox, where => …, max_allowable_offset => …, page_size => …)`: Final Critical Habitat Features.

```sql
SELECT * FROM usfws_critical_habitat_final_critical_habitat_features(ARRAY[-84.5, 30.0, -83.5, 31.0]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 1000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `singlmulti` | varchar |  |
| `comname` | varchar | Legal common name of the species. |
| `sciname` | varchar | Binomial or trinomial scientific name of the species. |
| `spcode` | varchar | 4-character USFWS species code of the species the critical habitat is for (see ECOS). |
| `vipcode` | varchar | 3-character USFWS population code of the listed population the critical habitat is for (e.g. V01, I01). |
| `entity_id` | bigint |  |
| `unit` | varchar | Critical habitat unit code as described in the Federal Register document. |
| `subunit` | varchar | Critical habitat subunit code as described in the Federal Register document. |
| `unitname` | varchar | Critical habitat unit name as described in the Federal Register document. |
| `subunitname` | varchar | Critical habitat subunit name as described in the Federal Register document. |
| `status` | varchar | Critical habitat status: Final, Proposed, Exempt / Excluded (Exempt 4a3 or Excluded 4b2), Vacated (by court order). |
| `leadoffice` | bigint | Cost center code of the lead USFWS office. |
| `coopoffice` | varchar | Cost center code of the cooperating USFWS office ("None" if there is none). |
| `coopofmore` | varchar | Cost center codes of additional cooperating USFWS offices, comma-separated. |
| `fedreg` | varchar | Federal Register citation of the critical habitat rule: <volume>FR<first page> (e.g. 60FR26255). |
| `pubdate` | varchar | Federal Register publication date of the rule, text YYYYMMDD. |
| `effectdate` | varchar | Effective date of the critical habitat designation, text YYYYMMDD. |
| `vacatedate` | varchar | Date the critical habitat designation was vacated, text YYYYMMDD. |
| `accuracy` | varchar | Accuracy concerns: Temporal, Seasonal, Tidal, Historical, Source or Other Adjustment (see metadata); "Please check current species specific shapefile" = unknown. |
| `source_id` | bigint | Identifier used only for USFWS internal purposes. |
| `objectid_1` | bigint |  |
| `listing_status` | varchar | ESA listing status of the species: Endangered, Threatened, Resolved Taxon. |
| `GlobalID` | varchar | Globally unique row id assigned by ArcGIS. |
| `Shape__Area` | double | Area of the geometry in the service's spatial reference units. |
| `Shape__Length` | double | Length of the geometry's boundary in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolygon, EPSG:4326 |

### usfws_critical_habitat_proposed_critical_habitat_features

`usfws_critical_habitat_proposed_critical_habitat_features(bbox, where => …, max_allowable_offset => …, page_size => …)`: Proposed Critical Habitat Features.

```sql
SELECT * FROM usfws_critical_habitat_proposed_critical_habitat_features(ARRAY[-84.5, 30.0, -83.5, 31.0]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 1000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | objectid_1 |
| `singlmulti` | varchar |  |
| `comname` | varchar | Legal common name of the species. |
| `sciname` | varchar | Binomial or trinomial scientific name of the species. |
| `spcode` | varchar | 4-character USFWS species code of the species the critical habitat is for (see ECOS). |
| `vipcode` | varchar | 3-character USFWS population code of the listed population the critical habitat is for (e.g. V01, I01). |
| `unit` | varchar | Critical habitat unit code as described in the Federal Register document. |
| `subunit` | varchar | Critical habitat subunit code as described in the Federal Register document. |
| `unitname` | varchar | Critical habitat unit name as described in the Federal Register document. |
| `status` | varchar | Critical habitat status: Final, Proposed, Exempt / Excluded (Exempt 4a3 or Excluded 4b2), Vacated (by court order). |
| `leadoffice` | bigint | Cost center code of the lead USFWS office. |
| `coopoffice` | varchar | Cost center code of the cooperating USFWS office ("None" if there is none). |
| `coopofmore` | varchar | Cost center codes of additional cooperating USFWS offices, comma-separated. |
| `fedreg` | varchar | Federal Register citation of the critical habitat rule: <volume>FR<first page> (e.g. 60FR26255). |
| `pubdate` | varchar | Federal Register publication date of the rule, text YYYYMMDD. |
| `effectdate` | varchar | Effective date of the critical habitat designation, text YYYYMMDD. |
| `vacatedate` | varchar | Date the critical habitat designation was vacated, text YYYYMMDD. |
| `accuracy` | varchar | Accuracy concerns: Temporal, Seasonal, Tidal, Historical, Source or Other Adjustment (see metadata); "Please check current species specific shapefile" = unknown. |
| `source_id` | bigint | Identifier used only for USFWS internal purposes. |
| `entity_id` | bigint |  |
| `subunitname` | varchar | Critical habitat subunit name as described in the Federal Register document. |
| `objectid_1` | bigint |  |
| `listing_status` | varchar | ESA listing status of the species: Endangered, Threatened, Resolved Taxon. |
| `GlobalID` | varchar | Globally unique row id assigned by ArcGIS. |
| `Shape__Area` | double | Area of the geometry in the service's spatial reference units. |
| `Shape__Length` | double | Length of the geometry's boundary in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolygon, EPSG:4326 |

### usfws_wetlands

`usfws_wetlands(bbox, where => …, page_size => …)`: National Wetlands Inventory.

```sql
SELECT * FROM usfws_wetlands(ARRAY[-90.35, 32.20, -90.05, 32.45]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields |
| `page_size` | bigint | 500 | features per request (the layer's maxRecordCount is 500); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `WETLAND_TYPE` | varchar | e.g. Freshwater Forested/Shrub Wetland, Riverine |
| `ATTRIBUTE` | varchar | Cowardin classification code |
| `ACRES` | double | area in acres |
| `geometry` | varchar (WKT) | polygon, EPSG:4326 |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks the ArcGIS server for pages of GeoJSON with only the columns of the function, or with
all fields if their names are too long for a URL. It asks for one page, then for 2
and 4 at a time, until a page is not full and the server does not say that there is more. Features are parsed a few
MB at a time, because they take several times the memory of their text.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:usfws` builds `bazel-bin/usfws.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [usfws_critical_habitat](https://ecos.fws.gov/ecp/report/table/critical-habitat.html) | Public Domain (U.S. Government work) | U.S. Fish and Wildlife Service, Critical Habitat for Threatened and Endangered Species |
| [usfws](https://www.fws.gov/program/national-wetlands-inventory) | Public Domain (U.S. Government work) | U.S. Fish & Wildlife Service National Wetlands Inventory |
