patches applied to the underlying `.json` openapi spec files are split between:
- the corresponding `.json-patch` file, for anything that can't easily be done with progenitor
- in `build.rs`, for everything that can be done with progenitor
