<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>USFWS: U.S. Wetlands and Critical Habitats</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The wetlands of the United States and the critical
habitats of its threatened and endangered species, from the Fish and Wildlife Service. [More](docs/usfws.md).

```sql
SELECT * FROM usfws_critical_habitat_final_critical_habitat_features(ARRAY[-84.5, 30.0, -83.5, 31.0]) LIMIT 10
```

```sh
bazel build //:usfws   # bazel-bin/usfws.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
