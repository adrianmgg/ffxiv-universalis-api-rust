use std::{
    env,
    fs::{self, File},
    path::Path,
};

use progenitor::TypePatch;

fn main() {
    let mut generation_settings = progenitor::GenerationSettings::default();
    generation_settings.with_interface(progenitor::InterfaceStyle::Builder);

    #[rustfmt::skip]
    let renames = vec![
        ("UniversalisApplicationViewsV1CurrentlyShownView",
                                      "CurrentlyShownView"),
        ("UniversalisApplicationViewsV1HistoryView",
                                      "HistoryView"),
        ("UniversalisApplicationViewsV1ListingView",
                                      "ListingView"),
        ("UniversalisApplicationViewsV1MateriaView",
                                      "MateriaView"),
        ("UniversalisApplicationViewsV1MinimizedSaleView",
                                      "MinimizedSaleView"),
        ("UniversalisApplicationViewsV1SaleView",
                                      "SaleView"),
        ("UniversalisApplicationViewsV1TaxRatesView",
                                      "TaxRatesView"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardData",
                                      "AggregatedMarketBoardData"),
        ("UniversalisApplicationViewsV2CurrentlyShownMultiViewV2",
                                      "CurrentlyShownMultiView"),
        ("UniversalisApplicationViewsV2HistoryMultiViewV2",
                                      "HistoryMultiView"),
        ("UniversalisApplicationViewsV2UserListView",
                                      "UserListView"),
        ("UniversalisApplicationViewsV3GameDataCenter",
                                          "DataCenter"),
        ("UniversalisApplicationViewsV3GameWorld",
                                          "World"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataAggregatedResult",
         "AggregatedResultValue"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataAverageSalePrice",
                                                               "AverageSalePrice"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataAverageSalePriceEntry",
                                                               "AverageSalePriceEntry"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataDailySaleVelocity",
                                                               "DailySaleVelocity"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataDailySaleVelocityEntry",
                                                               "DailySaleVelocityEntry"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataMedianListing",
                                                               "MedianListing"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataMedianListingEntry",
                                                               "MedianListingEntry"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataMinListing",
                                                               "MinListing"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataMinListingEntry",
                                                               "MinListingEntry"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataRecentPurchase",
                                                               "RecentPurchase"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataRecentPurchaseEntry",
                                                               "RecentPurchaseEntry"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataResult",
         "AggregatedResult"),
        ("UniversalisApplicationViewsV2AggregatedMarketBoardDataWorldUploadTime",
                                                               "WorldUploadTime"),
    ];
    for (old_name, new_name) in renames {
        generation_settings.with_patch(old_name, TypePatch::default().with_rename(new_name));
    }

    do_codegen("universalis-v2", "universalis_v2", &generation_settings);
}

// based on progenitor's `build.rs` example
fn do_codegen(from: &str, to: &str, generation_settings: &progenitor::GenerationSettings) {
    let out_dir = Path::new(&env::var("OUT_DIR").unwrap()).to_path_buf();

    let src = format!("openapi/{from}.json");
    let src_patch = format!("openapi/{from}.json-patch");
    println!("cargo:rerun-if-changed={src}");
    println!("cargo:rerun-if-changed={src_patch}");

    let file = File::open(src).expect("openapi spec file should be present");
    let mut spec_data: serde_json::Value = serde_json::from_reader(file).unwrap();
    // FIXME i think they have their own patch fns actually, should probably use that instead
    let patch_file = File::open(src_patch).expect("openapi spec file should be present");
    let patch: json_patch::Patch = serde_json::from_reader(patch_file).unwrap();

    json_patch::patch(&mut spec_data, &patch).unwrap();

    let spec = serde_json::from_value(spec_data).unwrap();
    let mut generator = progenitor::Generator::new(generation_settings);

    let tokens = generator
        .generate_tokens(&spec)
        .expect("openapi spec should be valid, and should be accepted by progenitor");
    let ast = syn::parse2(tokens).unwrap();
    let content = prettyplease::unparse(&ast);

    let codegen_out_dir = out_dir.join("codegen");
    fs::create_dir_all(&codegen_out_dir).unwrap();
    fs::write(codegen_out_dir.join(to).with_added_extension("rs"), content).unwrap();
}
