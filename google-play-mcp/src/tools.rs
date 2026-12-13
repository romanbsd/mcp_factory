use mcp_factory_core::ExecutionKind;
use mcp_factory_core::MediaUploadOperation;
use mcp_factory_core::ParamBinding;
use mcp_factory_core::ParamLocation;
use mcp_factory_core::RestOperation;
use mcp_factory_core::ToolHints;
use mcp_factory_core::ToolSpec;
#[allow(dead_code)]
pub fn build_tools() -> Vec<ToolSpec> {
    operation_catalog()
        .iter()
        .map(|operation| (operation.build)())
        .collect()
}

/// All generated capabilities; creating this catalog does not parse any schema.
pub fn operation_catalog() -> &'static [mcp_factory_core::OperationDescriptor] {
    &[
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_createappstorehostedapp",
            build: build_operation_0,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_uploadimage",
            build: build_operation_1,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_uploadappstoreapppolicydeclarationfile",
            build: build_operation_2,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_updateappstorehostedapppublishstatus",
            build: build_operation_3,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_uploadapk",
            build: build_operation_4,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstoreappsreview_updateappstorehostedapp",
            build: build_operation_5,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appsigning_enrollApp",
            build: build_operation_6,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appsigning_rotateAppSigningKey",
            build: build_operation_7,
        },
        mcp_factory_core::OperationDescriptor {
            name: "systemapks_variants_get",
            build: build_operation_8,
        },
        mcp_factory_core::OperationDescriptor {
            name: "systemapks_variants_list",
            build: build_operation_9,
        },
        mcp_factory_core::OperationDescriptor {
            name: "systemapks_variants_download",
            build: build_operation_10,
        },
        mcp_factory_core::OperationDescriptor {
            name: "systemapks_variants_create",
            build: build_operation_11,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_get",
            build: build_operation_12,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_validate",
            build: build_operation_13,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_commit",
            build: build_operation_14,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_insert",
            build: build_operation_15,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_delete",
            build: build_operation_16,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_expansionfiles_get",
            build: build_operation_17,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_expansionfiles_patch",
            build: build_operation_18,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_expansionfiles_upload",
            build: build_operation_19,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_expansionfiles_update",
            build: build_operation_20,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_testers_patch",
            build: build_operation_21,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_testers_get",
            build: build_operation_22,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_testers_update",
            build: build_operation_23,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_images_upload",
            build: build_operation_24,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_images_delete",
            build: build_operation_25,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_images_deleteall",
            build: build_operation_26,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_images_list",
            build: build_operation_27,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_list",
            build: build_operation_28,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_patch",
            build: build_operation_29,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_update",
            build: build_operation_30,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_deleteall",
            build: build_operation_31,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_delete",
            build: build_operation_32,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_listings_get",
            build: build_operation_33,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_deobfuscationfiles_upload",
            build: build_operation_34,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_details_get",
            build: build_operation_35,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_details_update",
            build: build_operation_36,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_details_patch",
            build: build_operation_37,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_apks_upload",
            build: build_operation_38,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_apks_addexternallyhosted",
            build: build_operation_39,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_apks_list",
            build: build_operation_40,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_bundles_upload",
            build: build_operation_41,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_bundles_list",
            build: build_operation_42,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_tracks_create",
            build: build_operation_43,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_tracks_get",
            build: build_operation_44,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_tracks_update",
            build: build_operation_45,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_tracks_patch",
            build: build_operation_46,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_tracks_list",
            build: build_operation_47,
        },
        mcp_factory_core::OperationDescriptor {
            name: "edits_countryavailability_get",
            build: build_operation_48,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_convertRegionPrices",
            build: build_operation_49,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_batchUpdate",
            build: build_operation_50,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_patch",
            build: build_operation_51,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_delete",
            build: build_operation_52,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_list",
            build: build_operation_53,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_batchGet",
            build: build_operation_54,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_archive",
            build: build_operation_55,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_get",
            build: build_operation_56,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_create",
            build: build_operation_57,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_batchUpdateStates",
            build: build_operation_58,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_activate",
            build: build_operation_59,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_batchMigratePrices",
            build: build_operation_60,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_migratePrices",
            build: build_operation_61,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_delete",
            build: build_operation_62,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_deactivate",
            build: build_operation_63,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_batchUpdateStates",
            build: build_operation_64,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_delete",
            build: build_operation_65,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_patch",
            build: build_operation_66,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_deactivate",
            build: build_operation_67,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_batchGet",
            build: build_operation_68,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_batchUpdate",
            build: build_operation_69,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_activate",
            build: build_operation_70,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_get",
            build: build_operation_71,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_list",
            build: build_operation_72,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_subscriptions_basePlans_offers_create",
            build: build_operation_73,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_delete",
            build: build_operation_74,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_get",
            build: build_operation_75,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_batchGet",
            build: build_operation_76,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_list",
            build: build_operation_77,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_patch",
            build: build_operation_78,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_batchUpdate",
            build: build_operation_79,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_batchDelete",
            build: build_operation_80,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_batchUpdateStates",
            build: build_operation_81,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_batchDelete",
            build: build_operation_82,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchDelete",
            build: build_operation_83,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchGet",
            build: build_operation_84,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_activate",
            build: build_operation_85,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchUpdateStates",
            build: build_operation_86,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_deactivate",
            build: build_operation_87,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_cancel",
            build: build_operation_88,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_list",
            build: build_operation_89,
        },
        mcp_factory_core::OperationDescriptor {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchUpdate",
            build: build_operation_90,
        },
        mcp_factory_core::OperationDescriptor {
            name: "users_patch",
            build: build_operation_91,
        },
        mcp_factory_core::OperationDescriptor {
            name: "users_list",
            build: build_operation_92,
        },
        mcp_factory_core::OperationDescriptor {
            name: "users_create",
            build: build_operation_93,
        },
        mcp_factory_core::OperationDescriptor {
            name: "users_delete",
            build: build_operation_94,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstorecatalog_recentappviews_get",
            build: build_operation_95,
        },
        mcp_factory_core::OperationDescriptor {
            name: "appstorecatalog_recentupdateevents_list",
            build: build_operation_96,
        },
        mcp_factory_core::OperationDescriptor {
            name: "applications_dataSafety",
            build: build_operation_97,
        },
        mcp_factory_core::OperationDescriptor {
            name: "applications_tracks_releases_list",
            build: build_operation_98,
        },
        mcp_factory_core::OperationDescriptor {
            name: "applications_deviceTierConfigs_list",
            build: build_operation_99,
        },
        mcp_factory_core::OperationDescriptor {
            name: "applications_deviceTierConfigs_get",
            build: build_operation_100,
        },
        mcp_factory_core::OperationDescriptor {
            name: "applications_deviceTierConfigs_create",
            build: build_operation_101,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptionsv2_get",
            build: build_operation_102,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptionsv2_defer",
            build: build_operation_103,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptionsv2_revoke",
            build: build_operation_104,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptionsv2_cancel",
            build: build_operation_105,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_voidedpurchases_list",
            build: build_operation_106,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptions_defer",
            build: build_operation_107,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptions_cancel",
            build: build_operation_108,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_subscriptions_acknowledge",
            build: build_operation_109,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_products_get",
            build: build_operation_110,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_products_consume",
            build: build_operation_111,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_products_acknowledge",
            build: build_operation_112,
        },
        mcp_factory_core::OperationDescriptor {
            name: "purchases_productsv2_getproductpurchasev2",
            build: build_operation_113,
        },
        mcp_factory_core::OperationDescriptor {
            name: "reviews_reply",
            build: build_operation_114,
        },
        mcp_factory_core::OperationDescriptor {
            name: "reviews_list",
            build: build_operation_115,
        },
        mcp_factory_core::OperationDescriptor {
            name: "reviews_get",
            build: build_operation_116,
        },
        mcp_factory_core::OperationDescriptor {
            name: "grants_create",
            build: build_operation_117,
        },
        mcp_factory_core::OperationDescriptor {
            name: "grants_delete",
            build: build_operation_118,
        },
        mcp_factory_core::OperationDescriptor {
            name: "grants_patch",
            build: build_operation_119,
        },
        mcp_factory_core::OperationDescriptor {
            name: "externaltransactions_getexternaltransaction",
            build: build_operation_120,
        },
        mcp_factory_core::OperationDescriptor {
            name: "externaltransactions_createexternaltransaction",
            build: build_operation_121,
        },
        mcp_factory_core::OperationDescriptor {
            name: "externaltransactions_refundexternaltransaction",
            build: build_operation_122,
        },
        mcp_factory_core::OperationDescriptor {
            name: "internalappsharingartifacts_uploadbundle",
            build: build_operation_123,
        },
        mcp_factory_core::OperationDescriptor {
            name: "internalappsharingartifacts_uploadapk",
            build: build_operation_124,
        },
        mcp_factory_core::OperationDescriptor {
            name: "orders_refund",
            build: build_operation_125,
        },
        mcp_factory_core::OperationDescriptor {
            name: "orders_reviewrefund",
            build: build_operation_126,
        },
        mcp_factory_core::OperationDescriptor {
            name: "orders_batchget",
            build: build_operation_127,
        },
        mcp_factory_core::OperationDescriptor {
            name: "orders_get",
            build: build_operation_128,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_batchDelete",
            build: build_operation_129,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_get",
            build: build_operation_130,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_insert",
            build: build_operation_131,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_delete",
            build: build_operation_132,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_list",
            build: build_operation_133,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_update",
            build: build_operation_134,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_batchGet",
            build: build_operation_135,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_patch",
            build: build_operation_136,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inappproducts_batchUpdate",
            build: build_operation_137,
        },
        mcp_factory_core::OperationDescriptor {
            name: "generatedapks_list",
            build: build_operation_138,
        },
        mcp_factory_core::OperationDescriptor {
            name: "generatedapks_download",
            build: build_operation_139,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apprecovery_list",
            build: build_operation_140,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apprecovery_addTargeting",
            build: build_operation_141,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apprecovery_create",
            build: build_operation_142,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apprecovery_cancel",
            build: build_operation_143,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apprecovery_deploy",
            build: build_operation_144,
        },
        mcp_factory_core::OperationDescriptor {
            name: "anomalies_list",
            build: build_operation_145,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apps_fetchReleaseFilterOptions",
            build: build_operation_146,
        },
        mcp_factory_core::OperationDescriptor {
            name: "apps_search",
            build: build_operation_147,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_stuckbackgroundwakelockrate_get",
            build: build_operation_148,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_stuckbackgroundwakelockrate_query",
            build: build_operation_149,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_excessivewakeuprate_get",
            build: build_operation_150,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_excessivewakeuprate_query",
            build: build_operation_151,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_crashrate_query",
            build: build_operation_152,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_crashrate_get",
            build: build_operation_153,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_errors_counts_query",
            build: build_operation_154,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_errors_counts_get",
            build: build_operation_155,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_errors_reports_search",
            build: build_operation_156,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_errors_issues_search",
            build: build_operation_157,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_slowrenderingrate_get",
            build: build_operation_158,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_slowrenderingrate_query",
            build: build_operation_159,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_anrrate_query",
            build: build_operation_160,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_anrrate_get",
            build: build_operation_161,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_lmkrate_get",
            build: build_operation_162,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_lmkrate_query",
            build: build_operation_163,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_anonrssandswapmemoryusage_get",
            build: build_operation_164,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_anonrssandswapmemoryusage_query",
            build: build_operation_165,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_slowstartrate_get",
            build: build_operation_166,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_slowstartrate_query",
            build: build_operation_167,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_bitmapmemoryusage_get",
            build: build_operation_168,
        },
        mcp_factory_core::OperationDescriptor {
            name: "vitals_bitmapmemoryusage_query",
            build: build_operation_169,
        },
    ]
}
fn build_operation_0() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_createappstorehostedapp".to_string(),
            description: "Creates an app store hosted app. This must be called before any other RPCs for this hosted app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to create a new app record for an app store hosted app.","properties":{"packageName":{"description":"Required. Package name of the app.","type":"string"}},"type":"object"}},"required":["appStorePackageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps:create".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.createappstorehostedapp".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_1() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_uploadimage".to_string(),
            description: "Upload a screenshot or app icon for the hosted app. Returns an ID to track the image.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to upload an image.","properties":{},"type":"object"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["packageName","appStorePackageName","body","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/images:upload".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/images:upload".to_string(),
                accepted_content_types: vec![
"image/*".to_string(),
                ],
                max_size: Some(15728640),
            }),
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.uploadimage".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_2() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_uploadappstoreapppolicydeclarationfile".to_string(),
            description: "Upload a policy declaration file for the hosted app. Returns an ID to track the file.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to upload a policy declaration file.","properties":{"fileType":{"description":"Required. Type of the policy declaration file.","enum":["DECLARATION_FILE_TYPE_UNSPECIFIED","DECLARATION_FILE_TYPE_DOCUMENT"],"type":"string"}},"type":"object"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["packageName","appStorePackageName","body","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/policyDeclarationFiles:upload".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/policyDeclarationFiles:upload".to_string(),
                accepted_content_types: vec![
"application/pdf".to_string(),
"image/jpeg".to_string(),
"image/png".to_string(),
                ],
                max_size: Some(10485760),
            }),
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.uploadappstoreapppolicydeclarationfile".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_3() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_updateappstorehostedapppublishstatus".to_string(),
            description: "Updates the publish status of an app store hosted app. The default state after calling UpdateAppStoreHostedApp is PUBLISHED. It is not necessary to call this RPC explicitly to set an app to PUBLISHED.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to update the publish status of an app store hosted app. The default state for any app with an update is PUBLISHED. It is not necessary to call this RPC explicitly to set an app to PUBLISHED.","properties":{"publishState":{"description":"Required. The new publish state for the hosted app.","enum":["APP_STORE_APP_PUBLISH_STATE_UNSPECIFIED","APP_STORE_APP_PUBLISH_STATE_PUBLISHED","APP_STORE_APP_PUBLISH_STATE_UNPUBLISHED"],"type":"string"}},"type":"object"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["appStorePackageName","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}:updateAppStoreHostedAppPublishStatus".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.updateappstorehostedapppublishstatus".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_4() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_uploadapk".to_string(),
            description: "Upload an APK file for the hosted app. Returns an ID to track this APK.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to upload an APK.","properties":{},"type":"object"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["appStorePackageName","packageName","body","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/apks:upload".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/appstore/{appStorePackageName}/apps/{packageName}/apks:upload".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
"application/vnd.android.package-archive".to_string(),
                ],
                max_size: Some(10737418240),
            }),
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.uploadapk".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_5() -> ToolSpec {
    ToolSpec {
            name: "appstoreappsreview_updateappstorehostedapp".to_string(),
            description: "Updates details for an app hosted on an app store. Use this to provide details for a new app, or to update details for an existing app. The update will be sent for review immediately after creation.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. Package name of the third-party app store.","type":"string"},"body":{"description":"Request to update an app record for an app store hosted app.","properties":{"activeApks":{"description":"Information about active APKs of an app store hosted app.","properties":{"activeApkSets":{"description":"Required. List specifying which APK sets are distributed together. This list should contain all APKs that you're distributing for this app. Add an entry for each individual installable set of APKs.","items":{"description":"An installable set of active APKs. A set of APKs might only contain 1 APK if the app in question publishes using APKs. If the app uses app bundles (or a similar technology), this set should contain all APKs (even optional ones) that might be installed for this app. A set of APKs should be installable together. If certain APKs are exclusive to one another and cannot be installed together, then a separate AppStoreAppActiveApkSet should be created.","properties":{"baseApkId":{"description":"Required. The ID for the main base application module. Example: base.apk or app.apk.","type":"string"},"splitApkId":{"description":"Optional. IDs for split modules that might be installed in combination with the base APK. Can be empty if app bundles (or a similar technology) are not used. Example: config.en.apk.","items":{"type":"string"},"type":"array"}},"type":"object"},"type":"array"}},"type":"object"},"activeLocalizedStoreListings":{"description":"Required. Localized store listings details of the update.","items":{"description":"A localized store listing. These are the details about the app as shown in your app store.","properties":{"appIconId":{"description":"Required. Image ID generated from UploadImage for the main app icon.","type":"string"},"appName":{"description":"Required. The title of the app.","type":"string"},"fullDescription":{"description":"Required. Comprehensive description text about the app.","type":"string"},"languageCode":{"description":"Required. Language code (e.g., \"en-US\") of the listing.","type":"string"},"screenshotId":{"description":"Required. Multiple image IDs for screenshot galleries.","items":{"type":"string"},"type":"array"},"shortDescription":{"description":"Optional. Quick summary about the app.","type":"string"},"videoLink":{"description":"Optional. Link to a video about the app.","type":"string"}},"type":"object"},"type":"array"},"appDetails":{"description":"Details about the app.","properties":{"contactEmail":{"description":"Required. The app developer's contact email address.","type":"string"},"developerName":{"description":"Required. The app developer's name.","type":"string"},"developerWebsite":{"description":"Optional. Website link for the developer or app.","type":"string"}},"type":"object"},"packageName":{"description":"Required. Package name of the app.","type":"string"},"policyDeclarations":{"description":"Required. Policy declarations provided for the app.","items":{"description":"A policy declaration with its responses.","properties":{"declarationId":{"description":"Required. ID of the policy declaration.","type":"string"},"responses":{"description":"Required. Responses provided for this declaration.","items":{"description":"An individual response (answer) to a policy question about an app.","properties":{"booleanResponse":{"description":"Responses that will only ever be a boolean.","properties":{"value":{"description":"Required. Provided boolean value.","type":"boolean"}},"type":"object"},"documentResponse":{"description":"An uploaded document. Must be a single logical document (e.g. a financial license).","properties":{"documentId":{"description":"Required. ID of the uploaded document.","type":"string"},"expiryDate":{"description":"Represents a whole or partial calendar date, such as a birthday. The time of day and time zone are either specified elsewhere or are insignificant. The date is relative to the Gregorian Calendar. This can represent one of the following: * A full date, with non-zero year, month, and day values. * A month and day, with a zero year (for example, an anniversary). * A year on its own, with a zero month and a zero day. * A year and month, with a zero day (for example, a credit card expiration date). Related types: * google.type.TimeOfDay * google.type.DateTime * google.protobuf.Timestamp","properties":{"day":{"description":"Day of a month. Must be from 1 to 31 and valid for the year and month, or 0 to specify a year by itself or a year and month where the day isn't significant.","format":"int32","type":"integer"},"month":{"description":"Month of a year. Must be from 1 to 12, or 0 to specify a year without a month and day.","format":"int32","type":"integer"},"year":{"description":"Year of the date. Must be from 1 to 9999, or 0 to specify a date without a year.","format":"int32","type":"integer"}},"type":"object"},"nonExpiring":{"description":"Optional. True if confirmed that the document does not have an expiry date.","type":"boolean"}},"type":"object"},"groupResponse":{"description":"A repeated group of responses.","properties":{"groups":{"description":"Optional. Groups of responses to questions.","items":{"description":"A group of responses.","properties":{"responses":{"description":"Required. Responses within a group.","items":{"description":"An individual nested response to a policy question about an app. Nested responses are like regular responses but without groups.","properties":{"booleanResponse":{"description":"Responses that will only ever be a boolean.","properties":{"value":{"description":"Required. Provided boolean value.","type":"boolean"}},"type":"object"},"documentResponse":{"description":"An uploaded document. Must be a single logical document (e.g. a financial license).","properties":{"documentId":{"description":"Required. ID of the uploaded document.","type":"string"},"expiryDate":{"description":"Represents a whole or partial calendar date, such as a birthday. The time of day and time zone are either specified elsewhere or are insignificant. The date is relative to the Gregorian Calendar. This can represent one of the following: * A full date, with non-zero year, month, and day values. * A month and day, with a zero year (for example, an anniversary). * A year on its own, with a zero month and a zero day. * A year and month, with a zero day (for example, a credit card expiration date). Related types: * google.type.TimeOfDay * google.type.DateTime * google.protobuf.Timestamp","properties":{"day":{"description":"Day of a month. Must be from 1 to 31 and valid for the year and month, or 0 to specify a year by itself or a year and month where the day isn't significant.","format":"int32","type":"integer"},"month":{"description":"Month of a year. Must be from 1 to 12, or 0 to specify a year without a month and day.","format":"int32","type":"integer"},"year":{"description":"Year of the date. Must be from 1 to 9999, or 0 to specify a date without a year.","format":"int32","type":"integer"}},"type":"object"},"nonExpiring":{"description":"Optional. True if confirmed that the document does not have an expiry date.","type":"boolean"}},"type":"object"},"multipleChoiceResponse":{"description":"Any response where multiple options can be chosen from several possibilities.","properties":{"values":{"description":"Optional. Provided values.","items":{"type":"string"},"type":"array"}},"type":"object"},"questionId":{"description":"Required. ID of the question being answered.","type":"string"},"singleChoiceResponse":{"description":"Any response where a single option is chosen from several possibilities.","properties":{"value":{"description":"Required. Provided value.","type":"string"}},"type":"object"},"stringResponse":{"description":"Any response best encoded as a string. Includes URLs and multiline text fields.","properties":{"value":{"description":"Required. Provided string value.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"}},"type":"object"},"keyedGroupResponse":{"description":"A group of responses each identified by a distinct key within an allowed set.","properties":{"groups":{"description":"Optional. Groups of responses to questions. Each KeyedGroup.key must be unique within this list.","items":{"description":"A group of responses, with a key.","properties":{"key":{"description":"Required. Key for this group.","type":"string"},"responses":{"description":"Required. Responses in this group.","items":{"description":"An individual nested response to a policy question about an app. Nested responses are like regular responses but without groups.","properties":{"booleanResponse":{"description":"Responses that will only ever be a boolean.","properties":{"value":{"description":"Required. Provided boolean value.","type":"boolean"}},"type":"object"},"documentResponse":{"description":"An uploaded document. Must be a single logical document (e.g. a financial license).","properties":{"documentId":{"description":"Required. ID of the uploaded document.","type":"string"},"expiryDate":{"description":"Represents a whole or partial calendar date, such as a birthday. The time of day and time zone are either specified elsewhere or are insignificant. The date is relative to the Gregorian Calendar. This can represent one of the following: * A full date, with non-zero year, month, and day values. * A month and day, with a zero year (for example, an anniversary). * A year on its own, with a zero month and a zero day. * A year and month, with a zero day (for example, a credit card expiration date). Related types: * google.type.TimeOfDay * google.type.DateTime * google.protobuf.Timestamp","properties":{"day":{"description":"Day of a month. Must be from 1 to 31 and valid for the year and month, or 0 to specify a year by itself or a year and month where the day isn't significant.","format":"int32","type":"integer"},"month":{"description":"Month of a year. Must be from 1 to 12, or 0 to specify a year without a month and day.","format":"int32","type":"integer"},"year":{"description":"Year of the date. Must be from 1 to 9999, or 0 to specify a date without a year.","format":"int32","type":"integer"}},"type":"object"},"nonExpiring":{"description":"Optional. True if confirmed that the document does not have an expiry date.","type":"boolean"}},"type":"object"},"multipleChoiceResponse":{"description":"Any response where multiple options can be chosen from several possibilities.","properties":{"values":{"description":"Optional. Provided values.","items":{"type":"string"},"type":"array"}},"type":"object"},"questionId":{"description":"Required. ID of the question being answered.","type":"string"},"singleChoiceResponse":{"description":"Any response where a single option is chosen from several possibilities.","properties":{"value":{"description":"Required. Provided value.","type":"string"}},"type":"object"},"stringResponse":{"description":"Any response best encoded as a string. Includes URLs and multiline text fields.","properties":{"value":{"description":"Required. Provided string value.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"}},"type":"object"},"multipleChoiceResponse":{"description":"Any response where multiple options can be chosen from several possibilities.","properties":{"values":{"description":"Optional. Provided values.","items":{"type":"string"},"type":"array"}},"type":"object"},"questionId":{"description":"Required. ID of the question being answered.","type":"string"},"singleChoiceResponse":{"description":"Any response where a single option is chosen from several possibilities.","properties":{"value":{"description":"Required. Provided value.","type":"string"}},"type":"object"},"stringResponse":{"description":"Any response best encoded as a string. Includes URLs and multiline text fields.","properties":{"value":{"description":"Required. Provided string value.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"}},"type":"object"}},"required":["appStorePackageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstore/{appStorePackageName}/apps:update".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appstoreappsreview.updateappstorehostedapp".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_6() -> ToolSpec {
    ToolSpec {
            name: "appsigning_enrollApp".to_string(),
            description: "Enrolls an app in Play App Signing using a self-hosted Google Cloud KMS key. Warning: Do not use this method for standard Play App Signing enrollment. * Standard enrollment with Google-generated or Google-managed keys cannot be done via API. * This advanced API is strictly for enterprise organizations with mandatory compliance, regulatory, or policy requirements to retain key custody in an external Google Cloud KMS instance. * Prerequisites: Requires an active, properly configured Google Cloud KMS key with appropriate IAM permissions granted to Google Play before calling this method. See Help Center: https://support.google.com/googleplay/android-developer/answer/9842756".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to enroll an app into Play App Signing using a self-hosted Cloud KMS key.","properties":{"enrollExistingApp":{"description":"Enroll an existing app into Play signing.","properties":{"cloudKmsKey":{"description":"Reference to a private key hosted in developer-managed Google Cloud KMS.","properties":{"cryptoKeyVersionResource":{"description":"Required. Resource identifier of the private key hosted in Google Cloud KMS. The Google Play service account must be granted Decrypt and Sign permissions on this resource. Format: projects//locations//keyRings//cryptoKeys//cryptoKeyVersions/","type":"string"}},"type":"object"}},"type":"object"},"enrollNewApp":{"description":"Enroll a new app into Play signing.","properties":{"cloudKmsKeyAndCert":{"description":"Cloud KMS key and the certificate associated with the key.","properties":{"cloudKmsKey":{"description":"Reference to a private key hosted in developer-managed Google Cloud KMS.","properties":{"cryptoKeyVersionResource":{"description":"Required. Resource identifier of the private key hosted in Google Cloud KMS. The Google Play service account must be granted Decrypt and Sign permissions on this resource. Format: projects//locations//keyRings//cryptoKeys//cryptoKeyVersions/","type":"string"}},"type":"object"},"pemCertificate":{"description":"Required. Certificate associated with the key. The bytes must contain the certificate in PEM format.","format":"byte","type":"string"}},"type":"object"}},"type":"object"},"pemUploadCertificate":{"description":"The certificate associated with the upload key, in PEM format.","format":"byte","type":"string"}},"type":"object"},"name":{"description":"Required. Either package name or app ID of the app enrolling in Play Signing.","type":"string"}},"required":["name","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{name}/appSigning:enrollApp".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appsigning.enrollApp".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_7() -> ToolSpec {
    ToolSpec {
            name: "appsigning_rotateAppSigningKey".to_string(),
            description: "Rotates an app's signing key to a new self-hosted Google Cloud KMS key. Warning: This method only applies to apps enrolled with self-hosted Cloud KMS keys. For apps using standard Google-managed Play App Signing, key rotation requests must be initiated through the Google Play Console UI. See Help Center: https://support.google.com/googleplay/android-developer/answer/9842756".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to rotate an app's signing key.","properties":{"keyRotationReason":{"description":"Required. Reason for rotating the app key.","enum":["KEY_ROTATION_REASON_UNSPECIFIED","COMPROMISED_KEY","USE_STRONGER_KEY","USE_SAME_KEY_FOR_MULTIPLE_APPS","ROUTINE_KEY_UPGRADE","OTHER"],"type":"string"},"rotatedCloudKmsKey":{"description":"Message representing rotated Cloud KMS key. Consists of the Cloud KMS key and its associated proof of rotation.","properties":{"cloudKmsKeyAndCert":{"description":"Cloud KMS key and the certificate associated with the key.","properties":{"cloudKmsKey":{"description":"Reference to a private key hosted in developer-managed Google Cloud KMS.","properties":{"cryptoKeyVersionResource":{"description":"Required. Resource identifier of the private key hosted in Google Cloud KMS. The Google Play service account must be granted Decrypt and Sign permissions on this resource. Format: projects//locations//keyRings//cryptoKeys//cryptoKeyVersions/","type":"string"}},"type":"object"},"pemCertificate":{"description":"Required. Certificate associated with the key. The bytes must contain the certificate in PEM format.","format":"byte","type":"string"}},"type":"object"},"signingCertificateLineage":{"description":"Required. Proof-of-rotation. See [creating signing certificate lineages](https://developer.android.com/studio/command-line/apksigner#rotate_signing_keys_2).","format":"byte","type":"string"}},"type":"object"}},"type":"object"},"name":{"description":"Required. Either package name or app ID of the app rotating the signing key.","type":"string"}},"required":["name","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{name}/appSigning:rotateAppSigningKey".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appsigning.rotateAppSigningKey".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_8() -> ToolSpec {
    ToolSpec {
            name: "systemapks_variants_get".to_string(),
            description: "Returns a previously created system APK variant.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"variantId":{"description":"The ID of a previously created system APK variant.","format":"int64","type":"integer"},"versionCode":{"description":"The version code of the App Bundle.","format":"int64","type":"string"}},"required":["versionCode","packageName","variantId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/systemApks/{versionCode}/variants/{variantId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "variantId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("systemapks.variants.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_9() -> ToolSpec {
    ToolSpec {
            name: "systemapks_variants_list".to_string(),
            description: "Returns the list of previously created system APK variants.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"versionCode":{"description":"The version code of the App Bundle.","format":"int64","type":"string"}},"required":["packageName","versionCode"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/systemApks/{versionCode}/variants".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("systemapks.variants.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_10() -> ToolSpec {
    ToolSpec {
            name: "systemapks_variants_download".to_string(),
            description: "Downloads a previously created system APK which is suitable for inclusion in a system image.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"variantId":{"description":"The ID of a previously created system APK variant.","format":"int64","type":"integer"},"versionCode":{"description":"The version code of the App Bundle.","format":"int64","type":"string"}},"required":["variantId","packageName","versionCode"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/systemApks/{versionCode}/variants/{variantId}:download".to_string(),
                params: vec![
                    ParamBinding {
                        name: "variantId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("systemapks.variants.download".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_11() -> ToolSpec {
    ToolSpec {
            name: "systemapks_variants_create".to_string(),
            description: "Creates an APK which is suitable for inclusion in a system image from an already uploaded Android App Bundle.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"APK that is suitable for inclusion in a system image. The resource of SystemApksService.","properties":{"deviceSpec":{"description":"The device spec used to generate a system APK.","properties":{"screenDensity":{"description":"Screen dpi.","format":"int64","type":"integer"},"supportedAbis":{"description":"Supported ABI architectures in the order of preference. The values should be the string as reported by the platform, e.g. \"armeabi-v7a\", \"x86_64\".","items":{"type":"string"},"type":"array"},"supportedLocales":{"description":"All installed locales represented as BCP-47 strings, e.g. \"en-US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"options":{"description":"Options for system APKs.","properties":{"rotated":{"description":"Whether to use the rotated key for signing the system APK.","type":"boolean"},"uncompressedDexFiles":{"description":"Whether system APK was generated with uncompressed dex files.","type":"boolean"},"uncompressedNativeLibraries":{"description":"Whether system APK was generated with uncompressed native libraries.","type":"boolean"}},"type":"object"},"variantId":{"description":"Output only. The ID of a previously created system APK variant.","format":"int64","readOnly":true,"type":"integer"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"},"versionCode":{"description":"The version code of the App Bundle.","format":"int64","type":"string"}},"required":["packageName","versionCode","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/systemApks/{versionCode}/variants".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("systemapks.variants.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_12() -> ToolSpec {
    ToolSpec {
            name: "edits_get".to_string(),
            description: "Gets an app edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_13() -> ToolSpec {
    ToolSpec {
            name: "edits_validate".to_string(),
            description: "Validates an app edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}:validate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.validate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_14() -> ToolSpec {
    ToolSpec {
            name: "edits_commit".to_string(),
            description: "Commits an app edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"changesInReviewBehavior":{"description":"Optional. Specify how the API should behave if there are changes currently in review. If this value is not set, it will default to \"CANCEL_IN_REVIEW_AND_SUBMIT\", which will cancel the changes in review and then send all the changes for publishing.","enum":["CHANGES_IN_REVIEW_BEHAVIOR_TYPE_UNSPECIFIED","CANCEL_IN_REVIEW_AND_SUBMIT","ERROR_IF_IN_REVIEW"],"type":"string"},"changesNotSentForReview":{"description":"When a rejection happens, the parameter will make sure that the changes in this edit won't be reviewed until they are explicitly sent for review from within the Google Play Console UI. These changes will be added to any other changes that are not yet sent for review.","type":"boolean"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}:commit".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "changesInReviewBehavior".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "changesNotSentForReview".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.commit".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_15() -> ToolSpec {
    ToolSpec {
            name: "edits_insert".to_string(),
            description: "Creates a new edit for an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"An app edit. The resource for EditsService.","properties":{"expiryTimeSeconds":{"description":"Output only. The time (as seconds since Epoch) at which the edit will expire and will be no longer valid for use.","readOnly":true,"type":"string"},"id":{"description":"Output only. Identifier of the edit. Can be used in subsequent API calls.","readOnly":true,"type":"string"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.insert".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_16() -> ToolSpec {
    ToolSpec {
            name: "edits_delete".to_string(),
            description: "Deletes an app edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_17() -> ToolSpec {
    ToolSpec {
            name: "edits_expansionfiles_get".to_string(),
            description: "Fetches the expansion file configuration for the specified APK.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"apkVersionCode":{"description":"The version code of the APK whose expansion file configuration is being read or modified.","format":"int32","type":"integer"},"editId":{"description":"Identifier of the edit.","type":"string"},"expansionFileType":{"description":"The file type of the file configuration which is being read or modified.","enum":["expansionFileTypeUnspecified","main","patch"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["expansionFileType","packageName","editId","apkVersionCode"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/expansionFiles/{expansionFileType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "expansionFileType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "apkVersionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.expansionfiles.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_18() -> ToolSpec {
    ToolSpec {
            name: "edits_expansionfiles_patch".to_string(),
            description: "Patches the APK's expansion file configuration to reference another APK's expansion file. To add a new expansion file use the Upload method.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"apkVersionCode":{"description":"The version code of the APK whose expansion file configuration is being read or modified.","format":"int32","type":"integer"},"body":{"description":"An expansion file. The resource for ExpansionFilesService.","properties":{"fileSize":{"description":"If set, this field indicates that this APK has an expansion file uploaded to it: this APK does not reference another APK's expansion file. The field's value is the size of the uploaded expansion file in bytes.","format":"int64","type":"string"},"referencesVersion":{"description":"If set, this APK's expansion file references another APK's expansion file. The file_size field will not be set.","format":"int32","type":"integer"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"expansionFileType":{"description":"The file type of the expansion file configuration which is being updated.","enum":["expansionFileTypeUnspecified","main","patch"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["apkVersionCode","expansionFileType","packageName","editId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/expansionFiles/{expansionFileType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "apkVersionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "expansionFileType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.expansionfiles.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_19() -> ToolSpec {
    ToolSpec {
            name: "edits_expansionfiles_upload".to_string(),
            description: "Uploads a new expansion file and attaches to the specified APK.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"apkVersionCode":{"description":"The version code of the APK whose expansion file configuration is being read or modified.","format":"int32","type":"integer"},"editId":{"description":"Identifier of the edit.","type":"string"},"expansionFileType":{"description":"The file type of the expansion file configuration which is being updated.","enum":["expansionFileTypeUnspecified","main","patch"],"type":"string"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","apkVersionCode","editId","expansionFileType","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/expansionFiles/{expansionFileType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "apkVersionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "expansionFileType".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/expansionFiles/{expansionFileType}".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
                ],
                max_size: Some(2147483648),
            }),
        }),
            hints: ToolHints {
                title: Some("edits.expansionfiles.upload".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_20() -> ToolSpec {
    ToolSpec {
            name: "edits_expansionfiles_update".to_string(),
            description: "Updates the APK's expansion file configuration to reference another APK's expansion file. To add a new expansion file use the Upload method.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"apkVersionCode":{"description":"The version code of the APK whose expansion file configuration is being read or modified.","format":"int32","type":"integer"},"body":{"description":"An expansion file. The resource for ExpansionFilesService.","properties":{"fileSize":{"description":"If set, this field indicates that this APK has an expansion file uploaded to it: this APK does not reference another APK's expansion file. The field's value is the size of the uploaded expansion file in bytes.","format":"int64","type":"string"},"referencesVersion":{"description":"If set, this APK's expansion file references another APK's expansion file. The file_size field will not be set.","format":"int32","type":"integer"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"expansionFileType":{"description":"The file type of the file configuration which is being read or modified.","enum":["expansionFileTypeUnspecified","main","patch"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName","expansionFileType","apkVersionCode","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/expansionFiles/{expansionFileType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "expansionFileType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "apkVersionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.expansionfiles.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_21() -> ToolSpec {
    ToolSpec {
            name: "edits_testers_patch".to_string(),
            description: "Patches testers. Note: Testers resource does not support email lists.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"The testers of an app. The resource for TestersService. Note: while it is possible in the Play Console UI to add testers via email lists, email lists are not supported by this resource.","properties":{"googleGroups":{"description":"All testing Google Groups, as email addresses.","items":{"type":"string"},"type":"array"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"The track to update.","type":"string"}},"required":["packageName","editId","track","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/testers/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.testers.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_22() -> ToolSpec {
    ToolSpec {
            name: "edits_testers_get".to_string(),
            description: "Gets testers. Note: Testers resource does not support email lists.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"The track to read from.","type":"string"}},"required":["packageName","track","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/testers/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.testers.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_23() -> ToolSpec {
    ToolSpec {
            name: "edits_testers_update".to_string(),
            description: "Updates testers. Note: Testers resource does not support email lists.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"The testers of an app. The resource for TestersService. Note: while it is possible in the Play Console UI to add testers via email lists, email lists are not supported by this resource.","properties":{"googleGroups":{"description":"All testing Google Groups, as email addresses.","items":{"type":"string"},"type":"array"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"The track to update.","type":"string"}},"required":["editId","packageName","track","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/testers/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.testers.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_24() -> ToolSpec {
    ToolSpec {
            name: "edits_images_upload".to_string(),
            description: "Uploads an image of the specified language and image type, and adds to the edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"aiGeneratedState":{"description":"Optional. Whether the image was generated by AI. Attested by the developer.","enum":["aiGeneratedStateUnspecified","aiGeneratedStateNotAiGenerated","aiGeneratedStateAiGeneratedDeveloperAttested"],"type":"string"},"editId":{"description":"Identifier of the edit.","type":"string"},"imageType":{"description":"Type of the Image.","enum":["appImageTypeUnspecified","phoneScreenshots","sevenInchScreenshots","tenInchScreenshots","tvScreenshots","wearScreenshots","icon","featureGraphic","tvBanner"],"type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German). Providing a language that is not supported by the App is a no-op.","type":"string"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","language","imageType","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}/{imageType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "imageType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "aiGeneratedState".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}/{imageType}".to_string(),
                accepted_content_types: vec![
"image/*".to_string(),
                ],
                max_size: Some(15728640),
            }),
        }),
            hints: ToolHints {
                title: Some("edits.images.upload".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_25() -> ToolSpec {
    ToolSpec {
            name: "edits_images_delete".to_string(),
            description: "Deletes the image (specified by id) from the edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"imageId":{"description":"Unique identifier an image within the set of images attached to this edit.","type":"string"},"imageType":{"description":"Type of the Image.","enum":["appImageTypeUnspecified","phoneScreenshots","sevenInchScreenshots","tenInchScreenshots","tvScreenshots","wearScreenshots","icon","featureGraphic","tvBanner"],"type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["imageType","language","imageId","packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}/{imageType}/{imageId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "imageType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "imageId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.images.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_26() -> ToolSpec {
    ToolSpec {
            name: "edits_images_deleteall".to_string(),
            description: "Deletes all images for the specified language and image type. Returns an empty response if no images are found.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"imageType":{"description":"Type of the Image. Providing an image type that refers to no images is a no-op.","enum":["appImageTypeUnspecified","phoneScreenshots","sevenInchScreenshots","tenInchScreenshots","tvScreenshots","wearScreenshots","icon","featureGraphic","tvBanner"],"type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German). Providing a language that is not supported by the App is a no-op.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["language","packageName","editId","imageType"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}/{imageType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "imageType".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.images.deleteall".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_27() -> ToolSpec {
    ToolSpec {
            name: "edits_images_list".to_string(),
            description: "Lists all images. The response may be empty.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"imageType":{"description":"Type of the Image. Providing an image type that refers to no images will return an empty response.","enum":["appImageTypeUnspecified","phoneScreenshots","sevenInchScreenshots","tenInchScreenshots","tvScreenshots","wearScreenshots","icon","featureGraphic","tvBanner"],"type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German). There must be a store listing for the specified language.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","language","imageType"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}/{imageType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "imageType".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.images.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_28() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_list".to_string(),
            description: "Lists all localized store listings.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_29() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_patch".to_string(),
            description: "Patches a localized store listing.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A localized store listing. The resource for ListingsService.","properties":{"fullDescription":{"description":"Full description of the app.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"shortDescription":{"description":"Short description of the app.","type":"string"},"title":{"description":"Localized title of the app.","type":"string"},"video":{"description":"URL of a promotional YouTube video for the app.","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","language","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_30() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_update".to_string(),
            description: "Creates or updates a localized store listing.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A localized store listing. The resource for ListingsService.","properties":{"fullDescription":{"description":"Full description of the app.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"shortDescription":{"description":"Short description of the app.","type":"string"},"title":{"description":"Localized title of the app.","type":"string"},"video":{"description":"URL of a promotional YouTube video for the app.","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","language","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_31() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_deleteall".to_string(),
            description: "Deletes all store listings.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.deleteall".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_32() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_delete".to_string(),
            description: "Deletes a localized store listing.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","language"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_33() -> ToolSpec {
    ToolSpec {
            name: "edits_listings_get".to_string(),
            description: "Gets a localized store listing.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["language","editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/listings/{language}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "language".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.listings.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_34() -> ToolSpec {
    ToolSpec {
            name: "edits_deobfuscationfiles_upload".to_string(),
            description: "Uploads a new deobfuscation file and attaches to the specified APK.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"apkVersionCode":{"description":"The version code of the APK whose Deobfuscation File is being uploaded.","format":"int32","type":"integer"},"deobfuscationFileType":{"description":"The type of the deobfuscation file.","enum":["deobfuscationFileTypeUnspecified","proguard","nativeCode"],"type":"string"},"editId":{"description":"Unique identifier for this edit.","type":"string"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Unique identifier for the Android app.","type":"string"}},"required":["packageName","deobfuscationFileType","editId","apkVersionCode","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/deobfuscationFiles/{deobfuscationFileType}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "deobfuscationFileType".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "apkVersionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/{apkVersionCode}/deobfuscationFiles/{deobfuscationFileType}".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
                ],
                max_size: Some(1677721600),
            }),
        }),
            hints: ToolHints {
                title: Some("edits.deobfuscationfiles.upload".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_35() -> ToolSpec {
    ToolSpec {
            name: "edits_details_get".to_string(),
            description: "Gets details of an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/details".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.details.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_36() -> ToolSpec {
    ToolSpec {
            name: "edits_details_update".to_string(),
            description: "Updates details of an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"The app details. The resource for DetailsService.","properties":{"contactEmail":{"description":"The user-visible support email for this app.","type":"string"},"contactPhone":{"description":"The user-visible support telephone number for this app.","type":"string"},"contactWebsite":{"description":"The user-visible website for this app.","type":"string"},"defaultLanguage":{"description":"Default language code, in BCP 47 format (eg \"en-US\").","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/details".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.details.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_37() -> ToolSpec {
    ToolSpec {
            name: "edits_details_patch".to_string(),
            description: "Patches details of an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"The app details. The resource for DetailsService.","properties":{"contactEmail":{"description":"The user-visible support email for this app.","type":"string"},"contactPhone":{"description":"The user-visible support telephone number for this app.","type":"string"},"contactWebsite":{"description":"The user-visible website for this app.","type":"string"},"defaultLanguage":{"description":"Default language code, in BCP 47 format (eg \"en-US\").","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/details".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.details.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_38() -> ToolSpec {
    ToolSpec {
            name: "edits_apks_upload".to_string(),
            description: "Uploads an APK and adds to the current edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
"application/vnd.android.package-archive".to_string(),
                ],
                max_size: Some(10737418240),
            }),
        }),
            hints: ToolHints {
                title: Some("edits.apks.upload".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_39() -> ToolSpec {
    ToolSpec {
            name: "edits_apks_addexternallyhosted".to_string(),
            description: "Creates a new APK without uploading the APK itself to Google Play, instead hosting the APK at a specified URL. This function is only available to organizations using Managed Play whose application is configured to restrict distribution to the organizations.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to create a new externally hosted APK.","properties":{"externallyHostedApk":{"description":"Defines an APK available for this application that is hosted externally and not uploaded to Google Play. This function is only available to organizations using Managed Play whose application is configured to restrict distribution to the organizations.","properties":{"applicationLabel":{"description":"The application label.","type":"string"},"certificateBase64s":{"description":"A certificate (or array of certificates if a certificate-chain is used) used to sign this APK, represented as a base64 encoded byte array.","items":{"type":"string"},"type":"array"},"externallyHostedUrl":{"description":"The URL at which the APK is hosted. This must be an https URL.","type":"string"},"fileSha1Base64":{"description":"The sha1 checksum of this APK, represented as a base64 encoded byte array.","type":"string"},"fileSha256Base64":{"description":"The sha256 checksum of this APK, represented as a base64 encoded byte array.","type":"string"},"fileSize":{"description":"The file size in bytes of this APK.","format":"int64","type":"string"},"iconBase64":{"description":"The icon image from the APK, as a base64 encoded byte array.","type":"string"},"maximumSdk":{"description":"The maximum SDK supported by this APK (optional).","format":"int32","type":"integer"},"minimumSdk":{"description":"The minimum SDK targeted by this APK.","format":"int32","type":"integer"},"nativeCodes":{"description":"The native code environments supported by this APK (optional).","items":{"type":"string"},"type":"array"},"packageName":{"description":"The package name.","type":"string"},"usesFeatures":{"description":"The features required by this APK (optional).","items":{"type":"string"},"type":"array"},"usesPermissions":{"description":"The permissions requested by this APK.","items":{"description":"A permission used by this APK.","properties":{"maxSdkVersion":{"description":"Optionally, the maximum SDK version for which the permission is required.","format":"int32","type":"integer"},"name":{"description":"The name of the permission requested.","type":"string"}},"type":"object"},"type":"array"},"versionCode":{"description":"The version code of this APK.","format":"int32","type":"integer"},"versionName":{"description":"The version name of this APK.","type":"string"}},"type":"object"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks/externallyHosted".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.apks.addexternallyhosted".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_40() -> ToolSpec {
    ToolSpec {
            name: "edits_apks_list".to_string(),
            description: "Lists all current APKs of the app and edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/apks".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.apks.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_41() -> ToolSpec {
    ToolSpec {
            name: "edits_bundles_upload".to_string(),
            description: "Uploads a new Android App Bundle to this edit. If you are using the Google API client libraries, please increase the timeout of the http request before calling this endpoint (a timeout of 2 minutes is recommended). See [Timeouts and Errors](https://developers.google.com/api-client-library/java/google-api-java-client/errors) for an example in java.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"ackBundleInstallationWarning":{"description":"Deprecated. The installation warning has been removed, it's not necessary to set this field anymore.","type":"boolean"},"deviceTierConfigId":{"description":"Device tier config (DTC) to be used for generating deliverables (APKs). Contains id of the DTC or \"LATEST\" for last uploaded DTC.","type":"string"},"editId":{"description":"Identifier of the edit.","type":"string"},"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/bundles".to_string(),
                params: vec![
                    ParamBinding {
                        name: "deviceTierConfigId".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "ackBundleInstallationWarning".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{packageName}/edits/{editId}/bundles".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
                ],
                max_size: Some(53687091200),
            }),
        }),
            hints: ToolHints {
                title: Some("edits.bundles.upload".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_42() -> ToolSpec {
    ToolSpec {
            name: "edits_bundles_list".to_string(),
            description: "Lists all current Android App Bundles of the app and edit.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["editId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/bundles".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.bundles.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_43() -> ToolSpec {
    ToolSpec {
            name: "edits_tracks_create".to_string(),
            description: "Creates a new track.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Configurations of the new track.","properties":{"formFactor":{"description":"Required. Form factor of the new track. Defaults to the default track.","enum":["FORM_FACTOR_UNSPECIFIED","DEFAULT","WEAR","AUTOMOTIVE"],"type":"string"},"track":{"description":"Required. Identifier of the new track. For default tracks, this field consists of the track alias only. Form factor tracks have a special prefix as an identifier, for example `wear:production`, `automotive:production`. This prefix must match the value of the `form_factor` field, if it is not a default track. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"},"type":{"description":"Required. Type of the new track. Currently, the only supported value is closedTesting.","enum":["TRACK_TYPE_UNSPECIFIED","CLOSED_TESTING"],"type":"string"}},"type":"object"},"editId":{"description":"Required. Identifier of the edit.","type":"string"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["packageName","editId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/tracks".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.tracks.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_44() -> ToolSpec {
    ToolSpec {
            name: "edits_tracks_get".to_string(),
            description: "Gets a track.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"Identifier of the track. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"}},"required":["packageName","editId","track"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/tracks/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.tracks.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_45() -> ToolSpec {
    ToolSpec {
            name: "edits_tracks_update".to_string(),
            description: "Updates a track.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A track configuration. The resource for TracksService.","properties":{"releases":{"description":"In a read request, represents all active releases in the track. In an update request, represents desired changes.","items":{"description":"A release within a track.","properties":{"countryTargeting":{"description":"Country targeting specification.","properties":{"countries":{"description":"Countries to target, specified as two letter [CLDR codes](https://unicode.org/cldr/charts/latest/supplemental/territory_containment_un_m_49.html).","items":{"type":"string"},"type":"array"},"includeRestOfWorld":{"description":"Include \"rest of world\" as well as explicitly targeted countries.","type":"boolean"}},"type":"object"},"inAppUpdatePriority":{"description":"In-app update priority of the release. All newly added APKs in the release will be considered at this priority. Can take values in the range [0, 5], with 5 the highest priority. Defaults to 0. in_app_update_priority can not be updated once the release is rolled out. See https://developer.android.com/guide/playcore/in-app-updates.","format":"int32","type":"integer"},"name":{"description":"The release name. Not required to be unique. If not set, the name is generated from the APK's version_name. If the release contains multiple APKs, the name is generated from the date.","type":"string"},"releaseNotes":{"description":"A description of what is new in this release.","items":{"description":"Localized text in given language.","properties":{"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"text":{"description":"The text in the given language.","type":"string"}},"type":"object"},"type":"array"},"status":{"description":"The status of the release.","enum":["statusUnspecified","draft","inProgress","halted","completed"],"type":"string"},"userFraction":{"description":"Fraction of users who are eligible for a staged release. 0 < fraction < 1. Can only be set when status is \"inProgress\" or \"halted\".","format":"double","type":"number"},"versionCodes":{"description":"Version codes of all APKs in the release. Must include version codes to retain from previous releases.","items":{"format":"int64","type":"string"},"type":"array"}},"type":"object"},"type":"array"},"track":{"description":"Identifier of the track. Form factor tracks have a special prefix as an identifier, for example `wear:production`, `automotive:production`. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"Identifier of the track. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"}},"required":["track","packageName","editId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/tracks/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.tracks.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_46() -> ToolSpec {
    ToolSpec {
            name: "edits_tracks_patch".to_string(),
            description: "Patches a track.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A track configuration. The resource for TracksService.","properties":{"releases":{"description":"In a read request, represents all active releases in the track. In an update request, represents desired changes.","items":{"description":"A release within a track.","properties":{"countryTargeting":{"description":"Country targeting specification.","properties":{"countries":{"description":"Countries to target, specified as two letter [CLDR codes](https://unicode.org/cldr/charts/latest/supplemental/territory_containment_un_m_49.html).","items":{"type":"string"},"type":"array"},"includeRestOfWorld":{"description":"Include \"rest of world\" as well as explicitly targeted countries.","type":"boolean"}},"type":"object"},"inAppUpdatePriority":{"description":"In-app update priority of the release. All newly added APKs in the release will be considered at this priority. Can take values in the range [0, 5], with 5 the highest priority. Defaults to 0. in_app_update_priority can not be updated once the release is rolled out. See https://developer.android.com/guide/playcore/in-app-updates.","format":"int32","type":"integer"},"name":{"description":"The release name. Not required to be unique. If not set, the name is generated from the APK's version_name. If the release contains multiple APKs, the name is generated from the date.","type":"string"},"releaseNotes":{"description":"A description of what is new in this release.","items":{"description":"Localized text in given language.","properties":{"language":{"description":"Language localization code (a BCP-47 language tag; for example, \"de-AT\" for Austrian German).","type":"string"},"text":{"description":"The text in the given language.","type":"string"}},"type":"object"},"type":"array"},"status":{"description":"The status of the release.","enum":["statusUnspecified","draft","inProgress","halted","completed"],"type":"string"},"userFraction":{"description":"Fraction of users who are eligible for a staged release. 0 < fraction < 1. Can only be set when status is \"inProgress\" or \"halted\".","format":"double","type":"number"},"versionCodes":{"description":"Version codes of all APKs in the release. Must include version codes to retain from previous releases.","items":{"format":"int64","type":"string"},"type":"array"}},"type":"object"},"type":"array"},"track":{"description":"Identifier of the track. Form factor tracks have a special prefix as an identifier, for example `wear:production`, `automotive:production`. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"}},"type":"object"},"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"Identifier of the track. [More on track name](https://developers.google.com/android-publisher/tracks#ff-track-name)","type":"string"}},"required":["editId","packageName","track","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/tracks/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.tracks.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_47() -> ToolSpec {
    ToolSpec {
            name: "edits_tracks_list".to_string(),
            description: "Lists all tracks.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/tracks".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.tracks.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_48() -> ToolSpec {
    ToolSpec {
            name: "edits_countryavailability_get".to_string(),
            description: "Gets country availability.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"editId":{"description":"Identifier of the edit.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"track":{"description":"The track to read from.","type":"string"}},"required":["packageName","track","editId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/edits/{editId}/countryAvailability/{track}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "track".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "editId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("edits.countryavailability.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_49() -> ToolSpec {
    ToolSpec {
            name: "monetization_convertRegionPrices".to_string(),
            description: "Calculates the region prices, using today's exchange rate and country-specific pricing patterns, based on the price in the request for a set of regions.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for ConvertRegionPrices.","properties":{"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"productTaxCategoryCode":{"description":"Optional. Product tax category code in context. Product tax category determines the transaction tax rates applied to the product that will be factored into the price calculation. If not set, tax rates for the default product tax category will be used. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"}},"type":"object"},"packageName":{"description":"Required. The app package name.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/pricing:convertRegionPrices".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.convertRegionPrices".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_50() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_batchUpdate".to_string(),
            description: "Updates a batch of subscriptions. Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdateSubscription.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must update different subscriptions.","items":{"description":"Request message for UpdateSubscription.","properties":{"allowMissing":{"description":"Optional. If set to true, and the subscription with the given package_name and product_id doesn't exist, the subscription will be created. If a new subscription is created, update_mask is ignored.","type":"boolean"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"subscription":{"description":"A single subscription for an app.","properties":{"archived":{"description":"Output only. Deprecated: subscription archiving is not supported.","readOnly":true,"type":"boolean"},"basePlans":{"description":"The set of base plans for this subscription. Represents the prices and duration of the subscription if no other offers apply.","items":{"description":"A single base plan for a subscription.","properties":{"autoRenewingBasePlanType":{"description":"Represents a base plan that automatically renews at the end of its subscription period.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"legacyCompatible":{"description":"Whether the renewing base plan is backward compatible. The backward compatible base plan is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one renewing base plan can be marked as legacy compatible for a given subscription.","type":"boolean"},"legacyCompatibleSubscriptionOfferId":{"description":"Subscription offer id which is legacy compatible. The backward compatible subscription offer is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one subscription offer can be marked as legacy compatible for a given renewing base plan. To have no Subscription offer as legacy compatible set this field as empty string.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"basePlanId":{"description":"Required. Immutable. The unique identifier of this base plan. Must be unique within the subscription, and conform with RFC-1034. That is, this ID can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 63 characters.","type":"string"},"installmentsBasePlanType":{"description":"Represents an installments base plan where a user commits to a specified number of payments.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"committedPaymentsCount":{"description":"Required. Immutable. The number of payments the user is committed to. It is immutable after the base plan is created.","format":"int32","type":"integer"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"renewalType":{"description":"Required. Immutable. Installments base plan renewal type. Determines the behavior at the end of the initial commitment. The renewal type is immutable after the base plan is created.","enum":["RENEWAL_TYPE_UNSPECIFIED","RENEWAL_TYPE_RENEWS_WITHOUT_COMMITMENT","RENEWAL_TYPE_RENEWS_WITH_COMMITMENT"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"offerTags":{"description":"List of up to 20 custom tags specified for this base plan, and returned to the app through the billing library. Subscription offers for this base plan will also receive these offer tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"newSubscriberAvailability":{"description":"Whether the base plan is available for new subscribers in any new locations Play may launch in. If not specified, this will default to false.","type":"boolean"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"prepaidBasePlanType":{"description":"Represents a base plan that does not automatically renew at the end of the base plan, and must be manually renewed by the user.","properties":{"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"timeExtension":{"description":"Whether users should be able to extend this prepaid base plan in Google Play surfaces. Defaults to TIME_EXTENSION_ACTIVE if not specified.","enum":["TIME_EXTENSION_UNSPECIFIED","TIME_EXTENSION_ACTIVE","TIME_EXTENSION_INACTIVE"],"type":"string"}},"type":"object"},"regionalConfigs":{"description":"Region-specific information for this base plan.","items":{"description":"Configuration for a base plan specific to a region.","properties":{"newSubscriberAvailability":{"description":"Whether the base plan in the specified region is available for new subscribers. Existing subscribers will not have their subscription canceled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The state of the base plan, i.e. whether it's active. Draft and inactive base plans can be activated or deleted. Active base plans can be made inactive. Inactive base plans can be canceled. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"}},"type":"object"},"type":"array"},"listings":{"description":"Required. List of localized listings for this subscription. Must contain at least an entry for the default language of the parent app.","items":{"description":"The consumer-visible metadata of a subscription.","properties":{"benefits":{"description":"A list of benefits shown to the user on platforms such as the Play Store and in restoration flows in the language of this listing. Plain text. Ordered list of at most four benefits.","items":{"type":"string"},"type":"array"},"description":{"description":"The description of this subscription in the language of this listing. Maximum length - 200 characters. Plain text.","type":"string"},"languageCode":{"description":"Required. The language of this listing, as defined by BCP-47, e.g. \"en-US\".","type":"string"},"title":{"description":"Required. The title of this subscription in the language of this listing. Plain text.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must be composed of lower-case letters (a-z), numbers (0-9), underscores (_) and dots (.). It must start with a lower-case letter or number, and be between 1 and 40 (inclusive) characters in length.","type":"string"},"restrictedPaymentCountries":{"description":"Countries where the purchase of this product is restricted to payment methods registered in the same country. If empty, no payment location restrictions are imposed.","properties":{"regionCodes":{"description":"Required. Region codes to impose payment restrictions on, as defined by ISO 3166-2, e.g. \"US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"}},"type":"object"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be updated. Must be equal to the package_name field on all the Subscription resources.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions:batchUpdate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.batchUpdate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_51() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_patch".to_string(),
            description: "Updates an existing subscription.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"allowMissing":{"description":"Optional. If set to true, and the subscription with the given package_name and product_id doesn't exist, the subscription will be created. If a new subscription is created, update_mask is ignored.","type":"boolean"},"body":{"description":"A single subscription for an app.","properties":{"archived":{"description":"Output only. Deprecated: subscription archiving is not supported.","readOnly":true,"type":"boolean"},"basePlans":{"description":"The set of base plans for this subscription. Represents the prices and duration of the subscription if no other offers apply.","items":{"description":"A single base plan for a subscription.","properties":{"autoRenewingBasePlanType":{"description":"Represents a base plan that automatically renews at the end of its subscription period.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"legacyCompatible":{"description":"Whether the renewing base plan is backward compatible. The backward compatible base plan is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one renewing base plan can be marked as legacy compatible for a given subscription.","type":"boolean"},"legacyCompatibleSubscriptionOfferId":{"description":"Subscription offer id which is legacy compatible. The backward compatible subscription offer is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one subscription offer can be marked as legacy compatible for a given renewing base plan. To have no Subscription offer as legacy compatible set this field as empty string.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"basePlanId":{"description":"Required. Immutable. The unique identifier of this base plan. Must be unique within the subscription, and conform with RFC-1034. That is, this ID can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 63 characters.","type":"string"},"installmentsBasePlanType":{"description":"Represents an installments base plan where a user commits to a specified number of payments.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"committedPaymentsCount":{"description":"Required. Immutable. The number of payments the user is committed to. It is immutable after the base plan is created.","format":"int32","type":"integer"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"renewalType":{"description":"Required. Immutable. Installments base plan renewal type. Determines the behavior at the end of the initial commitment. The renewal type is immutable after the base plan is created.","enum":["RENEWAL_TYPE_UNSPECIFIED","RENEWAL_TYPE_RENEWS_WITHOUT_COMMITMENT","RENEWAL_TYPE_RENEWS_WITH_COMMITMENT"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"offerTags":{"description":"List of up to 20 custom tags specified for this base plan, and returned to the app through the billing library. Subscription offers for this base plan will also receive these offer tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"newSubscriberAvailability":{"description":"Whether the base plan is available for new subscribers in any new locations Play may launch in. If not specified, this will default to false.","type":"boolean"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"prepaidBasePlanType":{"description":"Represents a base plan that does not automatically renew at the end of the base plan, and must be manually renewed by the user.","properties":{"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"timeExtension":{"description":"Whether users should be able to extend this prepaid base plan in Google Play surfaces. Defaults to TIME_EXTENSION_ACTIVE if not specified.","enum":["TIME_EXTENSION_UNSPECIFIED","TIME_EXTENSION_ACTIVE","TIME_EXTENSION_INACTIVE"],"type":"string"}},"type":"object"},"regionalConfigs":{"description":"Region-specific information for this base plan.","items":{"description":"Configuration for a base plan specific to a region.","properties":{"newSubscriberAvailability":{"description":"Whether the base plan in the specified region is available for new subscribers. Existing subscribers will not have their subscription canceled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The state of the base plan, i.e. whether it's active. Draft and inactive base plans can be activated or deleted. Active base plans can be made inactive. Inactive base plans can be canceled. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"}},"type":"object"},"type":"array"},"listings":{"description":"Required. List of localized listings for this subscription. Must contain at least an entry for the default language of the parent app.","items":{"description":"The consumer-visible metadata of a subscription.","properties":{"benefits":{"description":"A list of benefits shown to the user on platforms such as the Play Store and in restoration flows in the language of this listing. Plain text. Ordered list of at most four benefits.","items":{"type":"string"},"type":"array"},"description":{"description":"The description of this subscription in the language of this listing. Maximum length - 200 characters. Plain text.","type":"string"},"languageCode":{"description":"Required. The language of this listing, as defined by BCP-47, e.g. \"en-US\".","type":"string"},"title":{"description":"Required. The title of this subscription in the language of this listing. Plain text.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must be composed of lower-case letters (a-z), numbers (0-9), underscores (_) and dots (.). It must start with a lower-case letter or number, and be between 1 and 40 (inclusive) characters in length.","type":"string"},"restrictedPaymentCountries":{"description":"Countries where the purchase of this product is restricted to payment methods registered in the same country. If empty, no payment location restrictions are imposed.","properties":{"regionCodes":{"description":"Required. Region codes to impose payment restrictions on, as defined by ISO 3166-2, e.g. \"US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must be composed of lower-case letters (a-z), numbers (0-9), underscores (_) and dots (.). It must start with a lower-case letter or number, and be between 1 and 40 (inclusive) characters in length.","type":"string"},"regionsVersion.version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"required":["packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "updateMask".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "allowMissing".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "regionsVersion.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_52() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_delete".to_string(),
            description: "Deletes a subscription. A subscription can only be deleted if it has never had a base plan published.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) of the app of the subscription to delete.","type":"string"},"productId":{"description":"Required. The unique product ID of the subscription to delete.","type":"string"}},"required":["productId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_53() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_list".to_string(),
            description: "Lists all subscriptions under a given app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be read.","type":"string"},"pageSize":{"description":"The maximum number of subscriptions to return. The service may return fewer than this value. If unspecified, at most 50 subscriptions will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"A page token, received from a previous `ListSubscriptions` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `ListSubscriptions` must match the call that provided the page token.","type":"string"},"showArchived":{"description":"Deprecated: subscription archiving is not supported.","type":"boolean"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "showArchived".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_54() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_batchGet".to_string(),
            description: "Reads one or more subscriptions.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be retrieved. Must be equal to the package_name field on all the requests.","type":"string"},"productIds":{"description":"Required. A list of up to 100 subscription product IDs to retrieve. All the IDs must be different.","items":{"type":"string"},"type":"array"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productIds".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.batchGet".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_55() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_archive".to_string(),
            description: "Deprecated: subscription archiving is not supported.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Deprecated: subscription archiving is not supported.","properties":{},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the app of the subscription to delete.","type":"string"},"productId":{"description":"Required. The unique product ID of the subscription to delete.","type":"string"}},"required":["productId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}:archive".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.archive".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_56() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_get".to_string(),
            description: "Reads a single subscription.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) of the subscription to get.","type":"string"},"productId":{"description":"Required. The unique product ID of the subscription to get.","type":"string"}},"required":["productId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_57() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_create".to_string(),
            description: "Creates a new subscription. Newly added base plans will remain in draft state until activated.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A single subscription for an app.","properties":{"archived":{"description":"Output only. Deprecated: subscription archiving is not supported.","readOnly":true,"type":"boolean"},"basePlans":{"description":"The set of base plans for this subscription. Represents the prices and duration of the subscription if no other offers apply.","items":{"description":"A single base plan for a subscription.","properties":{"autoRenewingBasePlanType":{"description":"Represents a base plan that automatically renews at the end of its subscription period.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"legacyCompatible":{"description":"Whether the renewing base plan is backward compatible. The backward compatible base plan is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one renewing base plan can be marked as legacy compatible for a given subscription.","type":"boolean"},"legacyCompatibleSubscriptionOfferId":{"description":"Subscription offer id which is legacy compatible. The backward compatible subscription offer is returned by the Google Play Billing Library deprecated method querySkuDetailsAsync(). Only one subscription offer can be marked as legacy compatible for a given renewing base plan. To have no Subscription offer as legacy compatible set this field as empty string.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"basePlanId":{"description":"Required. Immutable. The unique identifier of this base plan. Must be unique within the subscription, and conform with RFC-1034. That is, this ID can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 63 characters.","type":"string"},"installmentsBasePlanType":{"description":"Represents an installments base plan where a user commits to a specified number of payments.","properties":{"accountHoldDuration":{"description":"Optional. Custom account hold period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and P60D. An empty field represents a recommended account hold, calculated as 60 days minus grace period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"committedPaymentsCount":{"description":"Required. Immutable. The number of payments the user is committed to. It is immutable after the base plan is created.","format":"int32","type":"integer"},"gracePeriodDuration":{"description":"Grace period of the subscription, specified in ISO 8601 format. Acceptable values must be in days and between P0D and the lesser of 30D and base plan billing period. If not specified, a default value will be used based on the billing period. The sum of gracePeriodDuration and accountHoldDuration must be between P30D and P60D days, inclusive.","type":"string"},"prorationMode":{"description":"The proration mode for the base plan determines what happens when a user switches to this plan from another base plan. If unspecified, defaults to CHARGE_ON_NEXT_BILLING_DATE.","enum":["SUBSCRIPTION_PRORATION_MODE_UNSPECIFIED","SUBSCRIPTION_PRORATION_MODE_CHARGE_ON_NEXT_BILLING_DATE","SUBSCRIPTION_PRORATION_MODE_CHARGE_FULL_PRICE_IMMEDIATELY"],"type":"string"},"renewalType":{"description":"Required. Immutable. Installments base plan renewal type. Determines the behavior at the end of the initial commitment. The renewal type is immutable after the base plan is created.","enum":["RENEWAL_TYPE_UNSPECIFIED","RENEWAL_TYPE_RENEWS_WITHOUT_COMMITMENT","RENEWAL_TYPE_RENEWS_WITH_COMMITMENT"],"type":"string"},"resubscribeState":{"description":"Whether users should be able to resubscribe to this base plan in Google Play surfaces. Defaults to RESUBSCRIBE_STATE_ACTIVE if not specified.","enum":["RESUBSCRIBE_STATE_UNSPECIFIED","RESUBSCRIBE_STATE_ACTIVE","RESUBSCRIBE_STATE_INACTIVE"],"type":"string"}},"type":"object"},"offerTags":{"description":"List of up to 20 custom tags specified for this base plan, and returned to the app through the billing library. Subscription offers for this base plan will also receive these offer tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"newSubscriberAvailability":{"description":"Whether the base plan is available for new subscribers in any new locations Play may launch in. If not specified, this will default to false.","type":"boolean"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"prepaidBasePlanType":{"description":"Represents a base plan that does not automatically renew at the end of the base plan, and must be manually renewed by the user.","properties":{"billingPeriodDuration":{"description":"Required. Immutable. Subscription period, specified in ISO 8601 format. For a list of acceptable billing periods, refer to the help center. The duration is immutable after the base plan is created.","type":"string"},"timeExtension":{"description":"Whether users should be able to extend this prepaid base plan in Google Play surfaces. Defaults to TIME_EXTENSION_ACTIVE if not specified.","enum":["TIME_EXTENSION_UNSPECIFIED","TIME_EXTENSION_ACTIVE","TIME_EXTENSION_INACTIVE"],"type":"string"}},"type":"object"},"regionalConfigs":{"description":"Region-specific information for this base plan.","items":{"description":"Configuration for a base plan specific to a region.","properties":{"newSubscriberAvailability":{"description":"Whether the base plan in the specified region is available for new subscribers. Existing subscribers will not have their subscription canceled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The state of the base plan, i.e. whether it's active. Draft and inactive base plans can be activated or deleted. Active base plans can be made inactive. Inactive base plans can be canceled. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"}},"type":"object"},"type":"array"},"listings":{"description":"Required. List of localized listings for this subscription. Must contain at least an entry for the default language of the parent app.","items":{"description":"The consumer-visible metadata of a subscription.","properties":{"benefits":{"description":"A list of benefits shown to the user on platforms such as the Play Store and in restoration flows in the language of this listing. Plain text. Ordered list of at most four benefits.","items":{"type":"string"},"type":"array"},"description":{"description":"The description of this subscription in the language of this listing. Maximum length - 200 characters. Plain text.","type":"string"},"languageCode":{"description":"Required. The language of this listing, as defined by BCP-47, e.g. \"en-US\".","type":"string"},"title":{"description":"Required. The title of this subscription in the language of this listing. Plain text.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must be composed of lower-case letters (a-z), numbers (0-9), underscores (_) and dots (.). It must start with a lower-case letter or number, and be between 1 and 40 (inclusive) characters in length.","type":"string"},"restrictedPaymentCountries":{"description":"Countries where the purchase of this product is restricted to payment methods registered in the same country. If empty, no payment location restrictions are imposed.","properties":{"regionCodes":{"description":"Required. Region codes to impose payment restrictions on, as defined by ISO 3166-2, e.g. \"US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the subscription should be created. Must be equal to the package_name field on the Subscription resource.","type":"string"},"productId":{"description":"Required. The ID to use for the subscription. For the requirements on this format, see the documentation of the product_id field on the Subscription resource.","type":"string"},"regionsVersion.version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "regionsVersion.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_58() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_batchUpdateStates".to_string(),
            description: "Activates or deactivates base plans across one or multiple subscriptions. Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdateBasePlanStates.","properties":{"requests":{"description":"Required. The update request list of up to 100 elements. All requests must update different base plans.","items":{"description":"Request message to update the state of a subscription base plan.","properties":{"activateBasePlanRequest":{"description":"Request message for ActivateBasePlan.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to activate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the base plan to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to activate.","type":"string"}},"type":"object"},"deactivateBasePlanRequest":{"description":"Request message for DeactivateBasePlan.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to deactivate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the base plan to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to deactivate.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated base plans.","type":"string"},"productId":{"description":"Required. The product ID of the parent subscription, if all updated base plans belong to the same subscription. If this batch update spans multiple subscriptions, set this field to \"-\". Must be set.","type":"string"}},"required":["packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans:batchUpdateStates".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.batchUpdateStates".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_59() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_activate".to_string(),
            description: "Activates a base plan. Once activated, base plans will be available to new subscribers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to activate.","type":"string"},"body":{"description":"Request message for ActivateBasePlan.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to activate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the base plan to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to activate.","type":"string"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the base plan to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to activate.","type":"string"}},"required":["productId","packageName","basePlanId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}:activate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.activate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_60() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_batchMigratePrices".to_string(),
            description: "Batch variant of the MigrateBasePlanPrices endpoint. Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchMigrateBasePlanPrices.","properties":{"requests":{"description":"Required. Up to 100 price migration requests. All requests must update different base plans.","items":{"description":"Request message for MigrateBasePlanPrices.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to update prices on.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. Package name of the parent app. Must be equal to the package_name field on the Subscription resource.","type":"string"},"productId":{"description":"Required. The ID of the subscription to update. Must be equal to the product_id field on the Subscription resource.","type":"string"},"regionalPriceMigrations":{"description":"Required. The regional prices to update.","items":{"description":"Configuration for migration of a legacy price cohort.","properties":{"oldestAllowedPriceVersionTime":{"description":"Required. Subscribers in all legacy price cohorts before this time will be migrated to the current price. Subscribers in any newer price cohorts are unaffected. Affected subscribers will receive one or more notifications from Google Play about the price change. Price decreases occur at the subscriber's next billing date. Price increases occur at the subscriber's next billing date following a notification period that varies by region and price increase type.","format":"date-time","type":"string"},"priceIncreaseType":{"description":"Optional. The requested type of price increase","enum":["PRICE_INCREASE_TYPE_UNSPECIFIED","PRICE_INCREASE_TYPE_OPT_IN","PRICE_INCREASE_TYPE_OPT_OUT"],"type":"string"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be created or updated. Must be equal to the package_name field on all the Subscription resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent subscription, if all updated offers belong to the same subscription. If this batch update spans multiple subscriptions, set this field to \"-\". Must be set.","type":"string"}},"required":["productId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans:batchMigratePrices".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.batchMigratePrices".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_61() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_migratePrices".to_string(),
            description: "Migrates subscribers from one or more legacy price cohorts to the current price. Requests result in Google Play notifying affected subscribers. Only up to 250 simultaneous legacy price cohorts are supported.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to update prices on.","type":"string"},"body":{"description":"Request message for MigrateBasePlanPrices.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to update prices on.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. Package name of the parent app. Must be equal to the package_name field on the Subscription resource.","type":"string"},"productId":{"description":"Required. The ID of the subscription to update. Must be equal to the product_id field on the Subscription resource.","type":"string"},"regionalPriceMigrations":{"description":"Required. The regional prices to update.","items":{"description":"Configuration for migration of a legacy price cohort.","properties":{"oldestAllowedPriceVersionTime":{"description":"Required. Subscribers in all legacy price cohorts before this time will be migrated to the current price. Subscribers in any newer price cohorts are unaffected. Affected subscribers will receive one or more notifications from Google Play about the price change. Price decreases occur at the subscriber's next billing date. Price increases occur at the subscriber's next billing date following a notification period that varies by region and price increase type.","format":"date-time","type":"string"},"priceIncreaseType":{"description":"Optional. The requested type of price increase","enum":["PRICE_INCREASE_TYPE_UNSPECIFIED","PRICE_INCREASE_TYPE_OPT_IN","PRICE_INCREASE_TYPE_OPT_OUT"],"type":"string"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. Package name of the parent app. Must be equal to the package_name field on the Subscription resource.","type":"string"},"productId":{"description":"Required. The ID of the subscription to update. Must be equal to the product_id field on the Subscription resource.","type":"string"}},"required":["basePlanId","packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}:migratePrices".to_string(),
                params: vec![
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.migratePrices".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_62() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_delete".to_string(),
            description: "Deletes a base plan. Can only be done for draft base plans. This action is irreversible.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The unique offer ID of the base plan to delete.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the base plan to delete.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to delete.","type":"string"}},"required":["productId","basePlanId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_63() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_deactivate".to_string(),
            description: "Deactivates a base plan. Once deactivated, the base plan will become unavailable to new subscribers, but existing subscribers will maintain their subscription".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to deactivate.","type":"string"},"body":{"description":"Request message for DeactivateBasePlan.","properties":{"basePlanId":{"description":"Required. The unique base plan ID of the base plan to deactivate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the base plan to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to deactivate.","type":"string"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the base plan to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the base plan to deactivate.","type":"string"}},"required":["basePlanId","packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}:deactivate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.deactivate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_64() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_batchUpdateStates".to_string(),
            description: "Updates a batch of subscription offer states. Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) for which the offers should be updated. May be specified as '-' to update offers from multiple base plans.","type":"string"},"body":{"description":"Request message for BatchUpdateSubscriptionOfferStates.","properties":{"requests":{"description":"Required. The update request list of up to 100 elements. All requests must update different offers.","items":{"description":"Request message to update the state of a subscription offer.","properties":{"activateSubscriptionOfferRequest":{"description":"Request message for ActivateSubscriptionOffer.","properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to activate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to activate.","type":"string"}},"type":"object"},"deactivateSubscriptionOfferRequest":{"description":"Request message for DeactivateSubscriptionOffer.","properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to deactivate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to deactivate.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated subscription offers. Must be equal to the package_name field on all the updated SubscriptionOffer resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent subscription, if all updated offers belong to the same subscription. If this request spans multiple subscriptions, set this field to \"-\". Must be set.","type":"string"}},"required":["basePlanId","productId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers:batchUpdateStates".to_string(),
                params: vec![
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.batchUpdateStates".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_65() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_delete".to_string(),
            description: "Deletes a subscription offer. Can only be done for draft offers. This action is irreversible.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to delete.","type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to delete.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to delete.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to delete.","type":"string"}},"required":["basePlanId","offerId","packageName","productId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers/{offerId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_66() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_patch".to_string(),
            description: "Updates an existing subscription offer.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"allowMissing":{"description":"Optional. If set to true, and the subscription offer with the given package_name, product_id, base_plan_id and offer_id doesn't exist, an offer will be created. If a new offer is created, update_mask is ignored.","type":"boolean"},"basePlanId":{"description":"Required. Immutable. The ID of the base plan to which this offer is an extension.","type":"string"},"body":{"description":"A single, temporary offer","properties":{"basePlanId":{"description":"Required. Immutable. The ID of the base plan to which this offer is an extension.","type":"string"},"offerId":{"description":"Required. Immutable. Unique ID of this subscription offer. Must be unique within the base plan.","type":"string"},"offerTags":{"description":"List of up to 20 custom tags specified for this offer, and returned to the app through the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in specified on a subscription offer.","properties":{"otherRegionsNewSubscriberAvailability":{"description":"Whether the subscription offer in any new locations Play may launch in the future. If not specified, this will default to false.","type":"boolean"}},"type":"object"},"packageName":{"description":"Required. Immutable. The package name of the app the parent subscription belongs to.","type":"string"},"phases":{"description":"Required. The phases of this subscription offer. Must contain at least one and at most two entries. Users will always receive all these phases in the specified order.","items":{"description":"A single phase of a subscription offer.","properties":{"duration":{"description":"Required. The duration of a single recurrence of this phase. Specified in ISO 8601 format.","type":"string"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in for a single offer phase.","properties":{"absoluteDiscounts":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"free":{"description":"Represents the free price override configuration for any new locations Play may launch for a single offer phase.","properties":{},"type":"object"},"otherRegionsPrices":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in any new locations Play may launch in.","format":"double","type":"number"}},"type":"object"},"recurrenceCount":{"description":"Required. The number of times this phase repeats. If this offer phase is not free, each recurrence charges the user the price of this offer phase.","format":"int32","type":"integer"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer phase. This list must contain exactly one entry for each region for which the subscription offer has a regional config.","items":{"description":"Configuration for a single phase of a subscription offer in a single region.","properties":{"absoluteDiscount":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"free":{"description":"Represents the free price override configuration for a single phase of a subscription offer","properties":{},"type":"object"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Immutable. The region to which this config applies.","type":"string"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in this region.","format":"double","type":"number"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"},"productId":{"description":"Required. Immutable. The ID of the parent subscription this offer belongs to.","type":"string"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer. Must contain at least one entry.","items":{"description":"Configuration for a subscription offer in a single region.","properties":{"newSubscriberAvailability":{"description":"Whether the subscription offer in the specified region is available for new subscribers. Existing subscribers will not have their subscription cancelled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"regionCode":{"description":"Required. Immutable. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The current state of this offer. Can be changed using Activate and Deactivate actions. NB: the base plan state supersedes this state, so an active offer may not be available if the base plan is not active.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"},"targeting":{"description":"Defines the rule a user needs to satisfy to receive this offer.","properties":{"acquisitionRule":{"description":"Represents a targeting rule of the form: User never had {scope} before.","properties":{"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"},"upgradeRule":{"description":"Represents a targeting rule of the form: User currently has {scope} [with billing period {billing_period}].","properties":{"billingPeriodDuration":{"description":"The specific billing period duration, specified in ISO 8601 format, that a user must be currently subscribed to to be eligible for this rule. If not specified, users subscribed to any billing period are matched.","type":"string"},"oncePerUser":{"description":"Limit this offer to only once per user. If set to true, a user can never be eligible for this offer again if they ever subscribed to this offer.","type":"boolean"},"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. Immutable. Unique ID of this subscription offer. Must be unique within the base plan.","type":"string"},"packageName":{"description":"Required. Immutable. The package name of the app the parent subscription belongs to.","type":"string"},"productId":{"description":"Required. Immutable. The ID of the parent subscription this offer belongs to.","type":"string"},"regionsVersion.version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"required":["productId","basePlanId","offerId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers/{offerId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "updateMask".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "regionsVersion.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "allowMissing".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_67() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_deactivate".to_string(),
            description: "Deactivates a subscription offer. Once deactivated, existing subscribers will maintain their subscription, but the offer will become unavailable to new subscribers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to deactivate.","type":"string"},"body":{"description":"Request message for DeactivateSubscriptionOffer.","properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to deactivate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to deactivate.","type":"string"}},"type":"object"},"offerId":{"description":"Required. The unique offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to deactivate.","type":"string"}},"required":["basePlanId","packageName","productId","offerId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers/{offerId}:deactivate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.deactivate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_68() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_batchGet".to_string(),
            description: "Reads one or more subscription offers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) for which the offers should be read. May be specified as '-' to read offers from multiple base plans.","type":"string"},"body":{"description":"Request message for BatchGetSubscriptionOffers endpoint.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must update different subscriptions.","items":{"description":"Request message for GetSubscriptionOffer.","properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to get.","type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to get.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to get.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to get.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be created or updated. Must be equal to the package_name field on all the requests.","type":"string"},"productId":{"description":"Required. The product ID of the parent subscription, if all updated offers belong to the same subscription. If this request spans multiple subscriptions, set this field to \"-\". Must be set.","type":"string"}},"required":["packageName","basePlanId","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.batchGet".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_69() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_batchUpdate".to_string(),
            description: "Updates a batch of subscription offers. Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) for which the offers should be updated. May be specified as '-' to update offers from multiple base plans.","type":"string"},"body":{"description":"Request message for BatchUpdateSubscriptionOffers.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must update different subscription offers.","items":{"description":"Request message for UpdateSubscriptionOffer.","properties":{"allowMissing":{"description":"Optional. If set to true, and the subscription offer with the given package_name, product_id, base_plan_id and offer_id doesn't exist, an offer will be created. If a new offer is created, update_mask is ignored.","type":"boolean"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"subscriptionOffer":{"description":"A single, temporary offer","properties":{"basePlanId":{"description":"Required. Immutable. The ID of the base plan to which this offer is an extension.","type":"string"},"offerId":{"description":"Required. Immutable. Unique ID of this subscription offer. Must be unique within the base plan.","type":"string"},"offerTags":{"description":"List of up to 20 custom tags specified for this offer, and returned to the app through the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in specified on a subscription offer.","properties":{"otherRegionsNewSubscriberAvailability":{"description":"Whether the subscription offer in any new locations Play may launch in the future. If not specified, this will default to false.","type":"boolean"}},"type":"object"},"packageName":{"description":"Required. Immutable. The package name of the app the parent subscription belongs to.","type":"string"},"phases":{"description":"Required. The phases of this subscription offer. Must contain at least one and at most two entries. Users will always receive all these phases in the specified order.","items":{"description":"A single phase of a subscription offer.","properties":{"duration":{"description":"Required. The duration of a single recurrence of this phase. Specified in ISO 8601 format.","type":"string"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in for a single offer phase.","properties":{"absoluteDiscounts":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"free":{"description":"Represents the free price override configuration for any new locations Play may launch for a single offer phase.","properties":{},"type":"object"},"otherRegionsPrices":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in any new locations Play may launch in.","format":"double","type":"number"}},"type":"object"},"recurrenceCount":{"description":"Required. The number of times this phase repeats. If this offer phase is not free, each recurrence charges the user the price of this offer phase.","format":"int32","type":"integer"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer phase. This list must contain exactly one entry for each region for which the subscription offer has a regional config.","items":{"description":"Configuration for a single phase of a subscription offer in a single region.","properties":{"absoluteDiscount":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"free":{"description":"Represents the free price override configuration for a single phase of a subscription offer","properties":{},"type":"object"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Immutable. The region to which this config applies.","type":"string"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in this region.","format":"double","type":"number"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"},"productId":{"description":"Required. Immutable. The ID of the parent subscription this offer belongs to.","type":"string"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer. Must contain at least one entry.","items":{"description":"Configuration for a subscription offer in a single region.","properties":{"newSubscriberAvailability":{"description":"Whether the subscription offer in the specified region is available for new subscribers. Existing subscribers will not have their subscription cancelled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"regionCode":{"description":"Required. Immutable. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The current state of this offer. Can be changed using Activate and Deactivate actions. NB: the base plan state supersedes this state, so an active offer may not be available if the base plan is not active.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"},"targeting":{"description":"Defines the rule a user needs to satisfy to receive this offer.","properties":{"acquisitionRule":{"description":"Represents a targeting rule of the form: User never had {scope} before.","properties":{"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"},"upgradeRule":{"description":"Represents a targeting rule of the form: User currently has {scope} [with billing period {billing_period}].","properties":{"billingPeriodDuration":{"description":"The specific billing period duration, specified in ISO 8601 format, that a user must be currently subscribed to to be eligible for this rule. If not specified, users subscribed to any billing period are matched.","type":"string"},"oncePerUser":{"description":"Limit this offer to only once per user. If set to true, a user can never be eligible for this offer again if they ever subscribed to this offer.","type":"boolean"},"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated subscription offers. Must be equal to the package_name field on all the updated SubscriptionOffer resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent subscription, if all updated offers belong to the same subscription. If this request spans multiple subscriptions, set this field to \"-\". Must be set.","type":"string"}},"required":["packageName","productId","basePlanId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers:batchUpdate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.batchUpdate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_70() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_activate".to_string(),
            description: "Activates a subscription offer. Once activated, subscription offers will be available to new subscribers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to activate.","type":"string"},"body":{"description":"Request message for ActivateSubscriptionOffer.","properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to activate.","type":"string"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to activate.","type":"string"}},"type":"object"},"offerId":{"description":"Required. The unique offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to activate.","type":"string"}},"required":["productId","packageName","basePlanId","offerId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers/{offerId}:activate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.activate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_71() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_get".to_string(),
            description: "Reads a single offer".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) of the offer to get.","type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to get.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to get.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) of the offer to get.","type":"string"}},"required":["offerId","productId","packageName","basePlanId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers/{offerId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_72() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_list".to_string(),
            description: "Lists all offers under a given subscription.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) for which the offers should be read. May be specified as '-' to read all offers under a subscription or an app. Must be specified as '-' if product_id is specified as '-'.","type":"string"},"packageName":{"description":"Required. The parent app (package name) for which the subscriptions should be read.","type":"string"},"pageSize":{"description":"The maximum number of subscriptions to return. The service may return fewer than this value. If unspecified, at most 50 subscriptions will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"A page token, received from a previous `ListSubscriptionsOffers` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `ListSubscriptionOffers` must match the call that provided the page token.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) for which the offers should be read. May be specified as '-' to read all offers under an app.","type":"string"}},"required":["productId","packageName","basePlanId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_73() -> ToolSpec {
    ToolSpec {
            name: "monetization_subscriptions_basePlans_offers_create".to_string(),
            description: "Creates a new subscription offer. Only auto-renewing base plans can have subscription offers. The offer state will be DRAFT until it is activated.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"basePlanId":{"description":"Required. The parent base plan (ID) for which the offer should be created. Must be equal to the base_plan_id field on the SubscriptionOffer resource.","type":"string"},"body":{"description":"A single, temporary offer","properties":{"basePlanId":{"description":"Required. Immutable. The ID of the base plan to which this offer is an extension.","type":"string"},"offerId":{"description":"Required. Immutable. Unique ID of this subscription offer. Must be unique within the base plan.","type":"string"},"offerTags":{"description":"List of up to 20 custom tags specified for this offer, and returned to the app through the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in specified on a subscription offer.","properties":{"otherRegionsNewSubscriberAvailability":{"description":"Whether the subscription offer in any new locations Play may launch in the future. If not specified, this will default to false.","type":"boolean"}},"type":"object"},"packageName":{"description":"Required. Immutable. The package name of the app the parent subscription belongs to.","type":"string"},"phases":{"description":"Required. The phases of this subscription offer. Must contain at least one and at most two entries. Users will always receive all these phases in the specified order.","items":{"description":"A single phase of a subscription offer.","properties":{"duration":{"description":"Required. The duration of a single recurrence of this phase. Specified in ISO 8601 format.","type":"string"},"otherRegionsConfig":{"description":"Configuration for any new locations Play may launch in for a single offer phase.","properties":{"absoluteDiscounts":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"free":{"description":"Represents the free price override configuration for any new locations Play may launch for a single offer phase.","properties":{},"type":"object"},"otherRegionsPrices":{"description":"Pricing information for any new locations Play may launch in.","properties":{"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in any new locations Play may launch in.","format":"double","type":"number"}},"type":"object"},"recurrenceCount":{"description":"Required. The number of times this phase repeats. If this offer phase is not free, each recurrence charges the user the price of this offer phase.","format":"int32","type":"integer"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer phase. This list must contain exactly one entry for each region for which the subscription offer has a regional config.","items":{"description":"Configuration for a single phase of a subscription offer in a single region.","properties":{"absoluteDiscount":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"free":{"description":"Represents the free price override configuration for a single phase of a subscription offer","properties":{},"type":"object"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Immutable. The region to which this config applies.","type":"string"},"relativeDiscount":{"description":"The fraction of the base plan price prorated over the phase duration that the user pays for this offer phase. For example, if the base plan price for this region is $12 for a period of 1 year, then a 50% discount for a phase of a duration of 3 months would correspond to a price of $1.50. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in this region.","format":"double","type":"number"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"},"productId":{"description":"Required. Immutable. The ID of the parent subscription this offer belongs to.","type":"string"},"regionalConfigs":{"description":"Required. The region-specific configuration of this offer. Must contain at least one entry.","items":{"description":"Configuration for a subscription offer in a single region.","properties":{"newSubscriberAvailability":{"description":"Whether the subscription offer in the specified region is available for new subscribers. Existing subscribers will not have their subscription cancelled if this value is set to false. If not specified, this will default to false.","type":"boolean"},"regionCode":{"description":"Required. Immutable. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"state":{"description":"Output only. The current state of this offer. Can be changed using Activate and Deactivate actions. NB: the base plan state supersedes this state, so an active offer may not be available if the base plan is not active.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE"],"readOnly":true,"type":"string"},"targeting":{"description":"Defines the rule a user needs to satisfy to receive this offer.","properties":{"acquisitionRule":{"description":"Represents a targeting rule of the form: User never had {scope} before.","properties":{"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"},"upgradeRule":{"description":"Represents a targeting rule of the form: User currently has {scope} [with billing period {billing_period}].","properties":{"billingPeriodDuration":{"description":"The specific billing period duration, specified in ISO 8601 format, that a user must be currently subscribed to to be eligible for this rule. If not specified, users subscribed to any billing period are matched.","type":"string"},"oncePerUser":{"description":"Limit this offer to only once per user. If set to true, a user can never be eligible for this offer again if they ever subscribed to this offer.","type":"boolean"},"scope":{"description":"Defines the scope of subscriptions which a targeting rule can match to target offers to users based on past or current entitlement.","properties":{"anySubscriptionInApp":{"description":"Represents the targeting rule scope corresponding to any subscription in the parent app.","properties":{},"type":"object"},"specificSubscriptionInApp":{"description":"The scope of the current targeting rule is the subscription with the specified subscription ID. Must be a subscription within the same parent app.","type":"string"},"thisSubscription":{"description":"Represents the targeting rule scope corresponding to the subscriptions in which this offer is defined.","properties":{},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"}},"type":"object"},"offerId":{"description":"Required. The ID to use for the offer. For the requirements on this format, see the documentation of the offer_id field on the SubscriptionOffer resource.","type":"string"},"packageName":{"description":"Required. The parent app (package name) for which the offer should be created. Must be equal to the package_name field on the Subscription resource.","type":"string"},"productId":{"description":"Required. The parent subscription (ID) for which the offer should be created. Must be equal to the product_id field on the SubscriptionOffer resource.","type":"string"},"regionsVersion.version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"required":["packageName","productId","basePlanId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/subscriptions/{productId}/basePlans/{basePlanId}/offers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "basePlanId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "regionsVersion.version".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.subscriptions.basePlans.offers.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_74() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_delete".to_string(),
            description: "Deletes a one-time product.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the one-time product to delete.","type":"string"},"productId":{"description":"Required. The one-time product ID of the one-time product to delete.","type":"string"}},"required":["productId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_75() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_get".to_string(),
            description: "Reads a single one-time product.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) of the product to retrieve.","type":"string"},"productId":{"description":"Required. The product ID of the product to retrieve.","type":"string"}},"required":["productId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_76() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_batchGet".to_string(),
            description: "Reads one or more one-time products.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) for which the products should be retrieved. Must be equal to the package_name field on all requests.","type":"string"},"productIds":{"description":"Required. A list of up to 100 product IDs to retrieve. All IDs must be different.","items":{"type":"string"},"type":"array"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productIds".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.batchGet".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_77() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_list".to_string(),
            description: "Lists all one-time products under a given app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) for which the one-time product should be read.","type":"string"},"pageSize":{"description":"Optional. The maximum number of one-time product to return. The service may return fewer than this value. If unspecified, at most 50 one-time products will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `ListOneTimeProducts` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `ListOneTimeProducts` must match the call that provided the page token.","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_78() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_patch".to_string(),
            description: "Creates or updates a one-time product.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"allowMissing":{"description":"Optional. If set to true, and the one-time product with the given package_name and product_id doesn't exist, the one-time product will be created. If a new one-time product is created, update_mask is ignored.","type":"boolean"},"body":{"description":"A single one-time product for an app.","properties":{"listings":{"description":"Required. Set of localized title and description data. Must not have duplicate entries with the same language_code.","items":{"description":"Regional store listing for a one-time product.","properties":{"description":{"description":"Required. The description of this product in the language of this listing. The maximum length is 200 characters.","type":"string"},"languageCode":{"description":"Required. The language of this listing, as defined by BCP-47, e.g., \"en-US\".","type":"string"},"title":{"description":"Required. The title of this product in the language of this listing. The maximum length is 55 characters.","type":"string"}},"type":"object"},"type":"array"},"offerTags":{"description":"Optional. List of up to 20 custom tags specified for this one-time product, and returned to the app through the billing library. Purchase options and offers for this product will also receive these tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Required. Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Required. Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must start with a number or lowercase letter, and can contain numbers (0-9), lowercase letters (a-z), underscores (_), and periods (.).","type":"string"},"purchaseOptions":{"description":"Required. The set of purchase options for this one-time product.","items":{"description":"A single purchase option for a one-time product.","properties":{"buyOption":{"description":"A purchase option that can be bought.","properties":{"legacyCompatible":{"description":"Optional. Whether this purchase option will be available in legacy PBL flows that do not support one-time products model. Up to one \"buy\" purchase option can be marked as backwards compatible.","type":"boolean"},"multiQuantityEnabled":{"description":"Optional. Whether this purchase option allows multi-quantity. Multi-quantity allows buyer to purchase more than one item in a single checkout.","type":"boolean"}},"type":"object"},"newRegionsConfig":{"description":"Pricing information for any new regions Play may launch in the future.","properties":{"availability":{"description":"Required. The regional availability for the new regions config. When set to AVAILABLE, the pricing information will be used for any new regions Play may launch in the future.","enum":["AVAILABILITY_UNSPECIFIED","AVAILABLE","NO_LONGER_AVAILABLE"],"type":"string"},"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"offerTags":{"description":"Optional. List of up to 20 custom tags specified for this purchase option, and returned to the app through the billing library. Offers for this purchase option will also receive these tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"purchaseOptionId":{"description":"Required. Immutable. The unique identifier of this purchase option. Must be unique within the one-time product. It must start with a number or lower-case letter, and can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-). The maximum length is 63 characters.","type":"string"},"regionalPricingAndAvailabilityConfigs":{"description":"Regional pricing and availability information for this purchase option.","items":{"description":"Regional pricing and availability configuration for a purchase option.","properties":{"availability":{"description":"The availability of the purchase option.","enum":["AVAILABILITY_UNSPECIFIED","AVAILABLE","NO_LONGER_AVAILABLE","AVAILABLE_IF_RELEASED","AVAILABLE_FOR_OFFERS_ONLY"],"type":"string"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g., \"US\".","type":"string"}},"type":"object"},"type":"array"},"rentOption":{"description":"A purchase option that can be rented.","properties":{"expirationPeriod":{"description":"Optional. The amount of time the user has after starting consuming the entitlement before it is revoked. Specified in ISO 8601 format.","type":"string"},"rentalPeriod":{"description":"Required. The amount of time a user has the entitlement for. Starts at purchase flow completion. Specified in ISO 8601 format.","type":"string"}},"type":"object"},"state":{"description":"Output only. The state of the purchase option, i.e., whether it's active. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE","INACTIVE_PUBLISHED"],"readOnly":true,"type":"string"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy and legal compliance for one-time product purchase options.","properties":{"withdrawalRightType":{"description":"Optional. Digital content or service classification for products distributed to users in eligible regions. If unset, it defaults to `WITHDRAWAL_RIGHT_DIGITAL_CONTENT`. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"}},"type":"object"}},"type":"object"},"type":"array"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"restrictedPaymentCountries":{"description":"Countries where the purchase of this product is restricted to payment methods registered in the same country. If empty, no payment location restrictions are imposed.","properties":{"regionCodes":{"description":"Required. Region codes to impose payment restrictions on, as defined by ISO 3166-2, e.g. \"US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy and legal compliance for one-time products.","properties":{"isTokenizedDigitalAsset":{"description":"Whether this one-time product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the one-time product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"regionalTaxConfigs":{"description":"Regional tax configuration.","items":{"description":"Details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"type":"array"}},"type":"object"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product upsert. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Required. Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must start with a number or lowercase letter, and can contain numbers (0-9), lowercase letters (a-z), underscores (_), and periods (.).","type":"string"},"regionsVersion.version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"required":["productId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/onetimeproducts/{productId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "allowMissing".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "regionsVersion.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "updateMask".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_79() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_batchUpdate".to_string(),
            description: "Creates or updates one or more one-time products.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdateOneTimeProduct.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must update different one-time products.","items":{"description":"Request message for UpdateOneTimeProduct.","properties":{"allowMissing":{"description":"Optional. If set to true, and the one-time product with the given package_name and product_id doesn't exist, the one-time product will be created. If a new one-time product is created, update_mask is ignored.","type":"boolean"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product upsert. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"oneTimeProduct":{"description":"A single one-time product for an app.","properties":{"listings":{"description":"Required. Set of localized title and description data. Must not have duplicate entries with the same language_code.","items":{"description":"Regional store listing for a one-time product.","properties":{"description":{"description":"Required. The description of this product in the language of this listing. The maximum length is 200 characters.","type":"string"},"languageCode":{"description":"Required. The language of this listing, as defined by BCP-47, e.g., \"en-US\".","type":"string"},"title":{"description":"Required. The title of this product in the language of this listing. The maximum length is 55 characters.","type":"string"}},"type":"object"},"type":"array"},"offerTags":{"description":"Optional. List of up to 20 custom tags specified for this one-time product, and returned to the app through the billing library. Purchase options and offers for this product will also receive these tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Required. Immutable. Package name of the parent app.","type":"string"},"productId":{"description":"Required. Immutable. Unique product ID of the product. Unique within the parent app. Product IDs must start with a number or lowercase letter, and can contain numbers (0-9), lowercase letters (a-z), underscores (_), and periods (.).","type":"string"},"purchaseOptions":{"description":"Required. The set of purchase options for this one-time product.","items":{"description":"A single purchase option for a one-time product.","properties":{"buyOption":{"description":"A purchase option that can be bought.","properties":{"legacyCompatible":{"description":"Optional. Whether this purchase option will be available in legacy PBL flows that do not support one-time products model. Up to one \"buy\" purchase option can be marked as backwards compatible.","type":"boolean"},"multiQuantityEnabled":{"description":"Optional. Whether this purchase option allows multi-quantity. Multi-quantity allows buyer to purchase more than one item in a single checkout.","type":"boolean"}},"type":"object"},"newRegionsConfig":{"description":"Pricing information for any new regions Play may launch in the future.","properties":{"availability":{"description":"Required. The regional availability for the new regions config. When set to AVAILABLE, the pricing information will be used for any new regions Play may launch in the future.","enum":["AVAILABILITY_UNSPECIFIED","AVAILABLE","NO_LONGER_AVAILABLE"],"type":"string"},"eurPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"usdPrice":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"offerTags":{"description":"Optional. List of up to 20 custom tags specified for this purchase option, and returned to the app through the billing library. Offers for this purchase option will also receive these tags in the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"purchaseOptionId":{"description":"Required. Immutable. The unique identifier of this purchase option. Must be unique within the one-time product. It must start with a number or lower-case letter, and can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-). The maximum length is 63 characters.","type":"string"},"regionalPricingAndAvailabilityConfigs":{"description":"Regional pricing and availability information for this purchase option.","items":{"description":"Regional pricing and availability configuration for a purchase option.","properties":{"availability":{"description":"The availability of the purchase option.","enum":["AVAILABILITY_UNSPECIFIED","AVAILABLE","NO_LONGER_AVAILABLE","AVAILABLE_IF_RELEASED","AVAILABLE_FOR_OFFERS_ONLY"],"type":"string"},"price":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g., \"US\".","type":"string"}},"type":"object"},"type":"array"},"rentOption":{"description":"A purchase option that can be rented.","properties":{"expirationPeriod":{"description":"Optional. The amount of time the user has after starting consuming the entitlement before it is revoked. Specified in ISO 8601 format.","type":"string"},"rentalPeriod":{"description":"Required. The amount of time a user has the entitlement for. Starts at purchase flow completion. Specified in ISO 8601 format.","type":"string"}},"type":"object"},"state":{"description":"Output only. The state of the purchase option, i.e., whether it's active. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","INACTIVE","INACTIVE_PUBLISHED"],"readOnly":true,"type":"string"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy and legal compliance for one-time product purchase options.","properties":{"withdrawalRightType":{"description":"Optional. Digital content or service classification for products distributed to users in eligible regions. If unset, it defaults to `WITHDRAWAL_RIGHT_DIGITAL_CONTENT`. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"}},"type":"object"}},"type":"object"},"type":"array"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"restrictedPaymentCountries":{"description":"Countries where the purchase of this product is restricted to payment methods registered in the same country. If empty, no payment location restrictions are imposed.","properties":{"regionCodes":{"description":"Required. Region codes to impose payment restrictions on, as defined by ISO 3166-2, e.g. \"US\".","items":{"type":"string"},"type":"array"}},"type":"object"},"taxAndComplianceSettings":{"description":"Details about taxation, Google Play policy and legal compliance for one-time products.","properties":{"isTokenizedDigitalAsset":{"description":"Whether this one-time product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the one-time product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"regionalTaxConfigs":{"description":"Regional tax configuration.","items":{"description":"Details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"type":"array"}},"type":"object"}},"type":"object"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the one-time products should be updated. Must be equal to the package_name field on all the OneTimeProduct resources.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts:batchUpdate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.batchUpdate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_80() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_batchDelete".to_string(),
            description: "Deletes one or more one-time products.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchDeleteOneTimeProduct.","properties":{"requests":{"description":"Required. A list of delete requests of up to 100 elements. All requests must delete different one-time products.","items":{"description":"Request message for deleting a one-time product.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the one-time product to delete.","type":"string"},"productId":{"description":"Required. The one-time product ID of the one-time product to delete.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) for which the one-time products should be deleted. Must be equal to the package_name field on all the OneTimeProduct resources.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts:batchDelete".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.batchDelete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_81() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_batchUpdateStates".to_string(),
            description: "Activates or deactivates purchase options across one or multiple one-time products.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdatePurchaseOptionStates.","properties":{"requests":{"description":"Required. The update request list of up to 100 elements. All requests must update different purchase options.","items":{"description":"Request message to update the state of a one-time product purchase option.","properties":{"activatePurchaseOptionRequest":{"description":"Request message for UpdatePurchaseOptionState.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the purchase option to activate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the purchase option to activate.","type":"string"},"purchaseOptionId":{"description":"Required. The purchase option ID of the purchase option to activate.","type":"string"}},"type":"object"},"deactivatePurchaseOptionRequest":{"description":"Request message for UpdatePurchaseOptionState.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the purchase option to deactivate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the purchase option to deactivate.","type":"string"},"purchaseOptionId":{"description":"Required. The purchase option ID of the purchase option to deactivate.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated purchase options.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all updated purchase options belong to the same one-time product. If this batch update spans multiple one-time products, set this field to \"-\".","type":"string"}},"required":["packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions:batchUpdateStates".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.batchUpdateStates".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_82() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_batchDelete".to_string(),
            description: "Deletes purchase options across one or multiple one-time products. By default this operation will fail if there are any existing offers under the deleted purchase options. Use the force parameter to override the default behavior.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchDeletePurchaseOption.","properties":{"requests":{"description":"Required. A list of delete requests of up to 100 elements. All requests must delete purchase options from different one-time products.","items":{"description":"Request message for deleting a purchase option.","properties":{"force":{"description":"Optional. This field has no effect for purchase options with no offers under them. For purchase options with associated offers: * If `force` is set to false (default), an error will be returned. * If `force` is set to true, any associated offers under the purchase option will be deleted.","type":"boolean"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Required. The parent app (package name) of the purchase option to delete.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the purchase option to delete.","type":"string"},"purchaseOptionId":{"description":"Required. The purchase option ID of the purchase option to delete.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the purchase options to delete.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all purchase options to delete belong to the same one-time product. If this batch delete spans multiple one-time products, set this field to \"-\".","type":"string"}},"required":["packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions:batchDelete".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.batchDelete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_83() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchDelete".to_string(),
            description: "Deletes one or more one-time product offers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchDeleteOneTimeProductOffers.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must correspond to different offers.","items":{"description":"Request message for deleting an one-time product offer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The unique offer ID of the offer to delete.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to delete.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to delete.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to delete.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the offers to delete. Must be equal to the package_name field on all the OneTimeProductOffer resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all offers to delete belong to the same product. If this request spans multiple one-time products, set this field to \"-\".","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) for which the offers should be deleted. May be specified as '-' to update offers from multiple purchase options.","type":"string"}},"required":["packageName","productId","purchaseOptionId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers:batchDelete".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.batchDelete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_84() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchGet".to_string(),
            description: "Reads one or more one-time product offers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for the BatchGetOneTimeProductOffers endpoint.","properties":{"requests":{"description":"Required. A list of get requests of up to 100 elements. All requests must retrieve different offers.","items":{"description":"Request message for GetOneTimeProductOffers.","properties":{"offerId":{"description":"Required. The unique offer ID of the offer to get.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to get.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to get.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to get.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated offers. Must be equal to the package_name field on all the updated OneTimeProductOffer resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all updated offers belong to the same product. If this request spans multiple one-time products, set this field to \"-\".","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) for which the offers should be updated. May be specified as '-' to update offers from multiple purchase options.","type":"string"}},"required":["purchaseOptionId","packageName","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.batchGet".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_85() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_activate".to_string(),
            description: "Activates a one-time product offer.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for ActivateOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to activate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to activate.","type":"string"}},"type":"object"},"offerId":{"description":"Required. The offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to activate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to activate.","type":"string"}},"required":["productId","purchaseOptionId","packageName","offerId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers/{offerId}:activate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.activate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_86() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchUpdateStates".to_string(),
            description: "Updates a batch of one-time product offer states.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdateOneTimeProductOfferStates.","properties":{"requests":{"description":"Required. The update request list of up to 100 elements. All requests must update different offers.","items":{"description":"Request message to update the state of a one-time product offer.","properties":{"activateOneTimeProductOfferRequest":{"description":"Request message for ActivateOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to activate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to activate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to activate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to activate.","type":"string"}},"type":"object"},"cancelOneTimeProductOfferRequest":{"description":"Request message for CancelOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to cancel.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to cancel.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to cancel.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to cancel.","type":"string"}},"type":"object"},"deactivateOneTimeProductOfferRequest":{"description":"Request message for DeactivateOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to deactivate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to deactivate.","type":"string"}},"type":"object"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated one-time product offers.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all updated offers belong to the same one-time product. If this batch update spans multiple one-time products, set this field to \"-\".","type":"string"},"purchaseOptionId":{"description":"Required. The purchase option ID of the parent purchase option, if all updated offers belong to the same purchase option. If this batch update spans multiple purchase options, set this field to \"-\".","type":"string"}},"required":["productId","packageName","purchaseOptionId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers:batchUpdateStates".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.batchUpdateStates".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_87() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_deactivate".to_string(),
            description: "Deactivates a one-time product offer.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for DeactivateOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to deactivate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to deactivate.","type":"string"}},"type":"object"},"offerId":{"description":"Required. The offer ID of the offer to deactivate.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to deactivate.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to deactivate.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to deactivate.","type":"string"}},"required":["offerId","productId","packageName","purchaseOptionId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers/{offerId}:deactivate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.deactivate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_88() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_cancel".to_string(),
            description: "Cancels a one-time product offer.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for CancelOneTimeProductOffer.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"offerId":{"description":"Required. The offer ID of the offer to cancel.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to cancel.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to cancel.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to cancel.","type":"string"}},"type":"object"},"offerId":{"description":"Required. The offer ID of the offer to cancel.","type":"string"},"packageName":{"description":"Required. The parent app (package name) of the offer to cancel.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) of the offer to cancel.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) of the offer to cancel.","type":"string"}},"required":["offerId","packageName","purchaseOptionId","productId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers/{offerId}:cancel".to_string(),
                params: vec![
                    ParamBinding {
                        name: "offerId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.cancel".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_89() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_list".to_string(),
            description: "Lists all offers under a given app, product, or purchase option.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. The parent app (package name) for which the offers should be read.","type":"string"},"pageSize":{"description":"Optional. The maximum number of offers to return. The service may return fewer than this value. If unspecified, at most 50 offers will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `ListOneTimeProductsOffers` call. Provide this to retrieve the subsequent page. When paginating, product_id, package_name and purchase_option_id provided to `ListOneTimeProductsOffersRequest` must match the call that provided the page token.","type":"string"},"productId":{"description":"Required. The parent one-time product (ID) for which the offers should be read. May be specified as '-' to read all offers under an app.","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) for which the offers should be read. May be specified as '-' to read all offers under a one-time product or an app. Must be specified as '-' if product_id is specified as '-'.","type":"string"}},"required":["productId","purchaseOptionId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_90() -> ToolSpec {
    ToolSpec {
            name: "monetization_onetimeproducts_purchaseOptions_offers_batchUpdate".to_string(),
            description: "Creates or updates one or more one-time product offers.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for BatchUpdateOneTimeProductOffers.","properties":{"requests":{"description":"Required. A list of update requests of up to 100 elements. All requests must update different offers.","items":{"description":"Request message for UpdateOneTimeProductOffer.","properties":{"allowMissing":{"description":"Optional. If set to true, and the offer with the given package_name, product_id, purchase_option_id and offer_id doesn't exist, an offer will be created. If a new offer is created, the update_mask is ignored.","type":"boolean"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this offer update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"oneTimeProductOffer":{"description":"A single offer for a one-time product.","properties":{"discountedOffer":{"description":"Configuration specific to discounted offers.","properties":{"endTime":{"description":"Time when the offer will stop being available.","format":"date-time","type":"string"},"redemptionLimit":{"description":"Optional. The number of times this offer can be redeemed. If unset or set to 0, allows for unlimited offer redemptions. Otherwise must be a number between 1 and 50 inclusive.","format":"int64","type":"string"},"startTime":{"description":"Time when the offer will start being available.","format":"date-time","type":"string"}},"type":"object"},"gameRewardOffer":{"description":"Configuration specific to game reward offers.","properties":{"redemptionLimit":{"description":"Optional. The number of times this offer can be redeemed. If unset or set to 0, allows for unlimited offer redemptions. Otherwise must be a number between 1 and 50 inclusive.","format":"int64","type":"string"}},"type":"object"},"offerId":{"description":"Required. Immutable. The ID of this product offer. Must be unique within the purchase option. It must start with a number or lower-case letter, and can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-). The maximum length is 63 characters.","type":"string"},"offerTags":{"description":"Optional. List of up to 20 custom tags specified for this offer, and returned to the app through the billing library.","items":{"description":"Represents a custom tag specified for a product offer.","properties":{"tag":{"description":"Must conform with RFC-1034. That is, this string can only contain lower-case letters (a-z), numbers (0-9), and hyphens (-), and be at most 20 characters.","type":"string"}},"type":"object"},"type":"array"},"packageName":{"description":"Required. Immutable. The package name of the app the parent product belongs to.","type":"string"},"preOrderOffer":{"description":"Configuration specific to pre-order offers.","properties":{"endTime":{"description":"Required. Time when the pre-order will stop being available.","format":"date-time","type":"string"},"priceChangeBehavior":{"description":"Required. Immutable. Specifies how price changes affect pre-existing pre-orders.","enum":["PRE_ORDER_PRICE_CHANGE_BEHAVIOR_UNSPECIFIED","PRE_ORDER_PRICE_CHANGE_BEHAVIOR_TWO_POINT_LOWEST","PRE_ORDER_PRICE_CHANGE_BEHAVIOR_NEW_ORDERS_ONLY"],"type":"string"},"releaseTime":{"description":"Required. Time on which the product associated with the pre-order will be released and the pre-order orders fulfilled.","format":"date-time","type":"string"},"startTime":{"description":"Required. Time when the pre-order will start being available.","format":"date-time","type":"string"}},"type":"object"},"productId":{"description":"Required. Immutable. The ID of the parent product this offer belongs to.","type":"string"},"purchaseOptionId":{"description":"Required. Immutable. The ID of the purchase option to which this offer is an extension.","type":"string"},"regionalPricingAndAvailabilityConfigs":{"description":"Set of regional pricing and availability information for this offer. Must not have duplicate entries with the same region_code.","items":{"description":"Regional pricing and availability configuration for a one-time product offer.","properties":{"absoluteDiscount":{"description":"Represents an amount of money with its currency type.","properties":{"currencyCode":{"description":"The three-letter currency code defined in ISO 4217.","type":"string"},"nanos":{"description":"Number of nano (10^-9) units of the amount. The value must be between -999,999,999 and +999,999,999 inclusive. If `units` is positive, `nanos` must be positive or zero. If `units` is zero, `nanos` can be positive, zero, or negative. If `units` is negative, `nanos` must be negative or zero. For example $-1.75 is represented as `units`=-1 and `nanos`=-750,000,000.","format":"int32","type":"integer"},"units":{"description":"The whole units of the amount. For example if `currencyCode` is `\"USD\"`, then 1 unit is one US dollar.","format":"int64","type":"string"}},"type":"object"},"availability":{"description":"Required. The availability for this region.","enum":["AVAILABILITY_UNSPECIFIED","AVAILABLE","NO_LONGER_AVAILABLE"],"type":"string"},"noOverride":{"description":"Options for one-time product offers without a regional price override.","properties":{},"type":"object"},"regionCode":{"description":"Required. Region code this configuration applies to, as defined by ISO 3166-2, e.g., \"US\".","type":"string"},"relativeDiscount":{"description":"The fraction of the purchase option price that the user pays for this offer. For example, if the purchase option price for this region is $12, then a 50% discount would correspond to a price of $6. The discount must be specified as a fraction strictly larger than 0 and strictly smaller than 1. The resulting price will be rounded to the nearest billable unit (e.g. cents for USD). The relative discount is considered invalid if the discounted price ends up being smaller than the minimum price allowed in this region.","format":"double","type":"number"}},"type":"object"},"type":"array"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"state":{"description":"Output only. The current state of this offer. This field cannot be changed by updating the resource. Use the dedicated endpoints instead.","enum":["STATE_UNSPECIFIED","DRAFT","ACTIVE","CANCELLED","INACTIVE"],"readOnly":true,"type":"string"}},"type":"object"},"regionsVersion":{"description":"The version of the available regions being used for the specified resource.","properties":{"version":{"description":"Required. A string representing the version of available regions being used for the specified resource. Regional prices and latest supported version for the resource have to be specified according to the information published in [this article](https://support.google.com/googleplay/android-developer/answer/10532353). Each time the supported locations substantially change, the version will be incremented. Using this field will ensure that creating and updating the resource with an older region's version and set of regional prices and currencies will succeed even though a new version is available.","type":"string"}},"type":"object"},"updateMask":{"description":"Required. The list of fields to be updated.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Required. The parent app (package name) of the updated offers. Must be equal to the package_name field on all the updated OneTimeProductOffer resources.","type":"string"},"productId":{"description":"Required. The product ID of the parent one-time product, if all updated offers belong to the same product. If this request spans multiple one-time products, set this field to \"-\".","type":"string"},"purchaseOptionId":{"description":"Required. The parent purchase option (ID) for which the offers should be updated. May be specified as '-' to update offers from multiple purchase options.","type":"string"}},"required":["packageName","productId","purchaseOptionId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/oneTimeProducts/{productId}/purchaseOptions/{purchaseOptionId}/offers:batchUpdate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "purchaseOptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("monetization.onetimeproducts.purchaseOptions.offers.batchUpdate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_91() -> ToolSpec {
    ToolSpec {
            name: "users_patch".to_string(),
            description: "Updates access for the user to the developer account.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A user resource.","properties":{"accessState":{"description":"Output only. The state of the user's access to the Play Console.","enum":["ACCESS_STATE_UNSPECIFIED","INVITED","INVITATION_EXPIRED","ACCESS_GRANTED","ACCESS_EXPIRED"],"readOnly":true,"type":"string"},"developerAccountPermissions":{"description":"Permissions for the user which apply across the developer account.","items":{"enum":["DEVELOPER_LEVEL_PERMISSION_UNSPECIFIED","CAN_SEE_ALL_APPS","CAN_VIEW_FINANCIAL_DATA_GLOBAL","CAN_MANAGE_PERMISSIONS_GLOBAL","CAN_EDIT_GAMES_GLOBAL","CAN_PUBLISH_GAMES_GLOBAL","CAN_REPLY_TO_REVIEWS_GLOBAL","CAN_MANAGE_PUBLIC_APKS_GLOBAL","CAN_MANAGE_TRACK_APKS_GLOBAL","CAN_MANAGE_TRACK_USERS_GLOBAL","CAN_MANAGE_PUBLIC_LISTING_GLOBAL","CAN_MANAGE_DRAFT_APPS_GLOBAL","CAN_CREATE_MANAGED_PLAY_APPS_GLOBAL","CAN_CHANGE_MANAGED_PLAY_SETTING_GLOBAL","CAN_MANAGE_ORDERS_GLOBAL","CAN_MANAGE_APP_CONTENT_GLOBAL","CAN_VIEW_NON_FINANCIAL_DATA_GLOBAL","CAN_VIEW_APP_QUALITY_GLOBAL","CAN_MANAGE_DEEPLINKS_GLOBAL","CAN_VIEW_CONNECTED_APPS_GLOBAL","CAN_EDIT_CONNECTED_APPS_GLOBAL"],"type":"string"},"type":"array"},"email":{"description":"Immutable. The user's email address.","type":"string"},"expirationTime":{"description":"The time at which the user's access expires, if set. When setting this value, it must always be in the future.","format":"date-time","type":"string"},"grants":{"description":"Output only. Per-app permissions for the user.","items":{"description":"An access grant resource.","properties":{"appLevelPermissions":{"description":"The permissions granted to the user for this app.","items":{"enum":["APP_LEVEL_PERMISSION_UNSPECIFIED","CAN_ACCESS_APP","CAN_VIEW_FINANCIAL_DATA","CAN_MANAGE_PERMISSIONS","CAN_REPLY_TO_REVIEWS","CAN_MANAGE_PUBLIC_APKS","CAN_MANAGE_TRACK_APKS","CAN_MANAGE_TRACK_USERS","CAN_MANAGE_PUBLIC_LISTING","CAN_MANAGE_DRAFT_APPS","CAN_MANAGE_ORDERS","CAN_MANAGE_APP_CONTENT","CAN_VIEW_NON_FINANCIAL_DATA","CAN_VIEW_APP_QUALITY","CAN_MANAGE_DEEPLINKS"],"type":"string"},"type":"array"},"name":{"description":"Required. Resource name for this grant, following the pattern \"developers/{developer}/users/{email}/grants/{package_name}\". If this grant is for a draft app, the app ID will be used in this resource name instead of the package name.","type":"string"},"packageName":{"description":"Immutable. The package name of the app. This will be empty for draft apps.","type":"string"}},"type":"object"},"readOnly":true,"type":"array"},"name":{"description":"Required. Resource name for this user, following the pattern \"developers/{developer}/users/{email}\".","type":"string"},"partial":{"description":"Output only. Whether there are more permissions for the user that are not represented here. This can happen if the caller does not have permission to manage all apps in the account. This is also `true` if this user is the account owner. If this field is `true`, it should be taken as a signal that this user cannot be fully managed via the API. That is, the API caller is not be able to manage all of the permissions this user holds, either because it doesn't know about them or because the user is the account owner.","readOnly":true,"type":"boolean"}},"type":"object"},"name":{"description":"Required. Resource name for this user, following the pattern \"developers/{developer}/users/{email}\".","type":"string"},"updateMask":{"description":"Optional. The list of fields to be updated.","type":"string"}},"required":["name","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "updateMask".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("users.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_92() -> ToolSpec {
    ToolSpec {
            name: "users_list".to_string(),
            description: "Lists all users with access to a developer account.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"pageSize":{"description":"The maximum number of results to return. This must be set to -1 to disable pagination.","format":"int32","type":"integer"},"pageToken":{"description":"A token received from a previous call to this method, in order to retrieve further results.","type":"string"},"parent":{"description":"Required. The developer account to fetch users from. Format: developers/{developer}","type":"string"}},"required":["parent"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+parent}/users".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("users.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_93() -> ToolSpec {
    ToolSpec {
            name: "users_create".to_string(),
            description: "Grant access for a user to the given developer account.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A user resource.","properties":{"accessState":{"description":"Output only. The state of the user's access to the Play Console.","enum":["ACCESS_STATE_UNSPECIFIED","INVITED","INVITATION_EXPIRED","ACCESS_GRANTED","ACCESS_EXPIRED"],"readOnly":true,"type":"string"},"developerAccountPermissions":{"description":"Permissions for the user which apply across the developer account.","items":{"enum":["DEVELOPER_LEVEL_PERMISSION_UNSPECIFIED","CAN_SEE_ALL_APPS","CAN_VIEW_FINANCIAL_DATA_GLOBAL","CAN_MANAGE_PERMISSIONS_GLOBAL","CAN_EDIT_GAMES_GLOBAL","CAN_PUBLISH_GAMES_GLOBAL","CAN_REPLY_TO_REVIEWS_GLOBAL","CAN_MANAGE_PUBLIC_APKS_GLOBAL","CAN_MANAGE_TRACK_APKS_GLOBAL","CAN_MANAGE_TRACK_USERS_GLOBAL","CAN_MANAGE_PUBLIC_LISTING_GLOBAL","CAN_MANAGE_DRAFT_APPS_GLOBAL","CAN_CREATE_MANAGED_PLAY_APPS_GLOBAL","CAN_CHANGE_MANAGED_PLAY_SETTING_GLOBAL","CAN_MANAGE_ORDERS_GLOBAL","CAN_MANAGE_APP_CONTENT_GLOBAL","CAN_VIEW_NON_FINANCIAL_DATA_GLOBAL","CAN_VIEW_APP_QUALITY_GLOBAL","CAN_MANAGE_DEEPLINKS_GLOBAL","CAN_VIEW_CONNECTED_APPS_GLOBAL","CAN_EDIT_CONNECTED_APPS_GLOBAL"],"type":"string"},"type":"array"},"email":{"description":"Immutable. The user's email address.","type":"string"},"expirationTime":{"description":"The time at which the user's access expires, if set. When setting this value, it must always be in the future.","format":"date-time","type":"string"},"grants":{"description":"Output only. Per-app permissions for the user.","items":{"description":"An access grant resource.","properties":{"appLevelPermissions":{"description":"The permissions granted to the user for this app.","items":{"enum":["APP_LEVEL_PERMISSION_UNSPECIFIED","CAN_ACCESS_APP","CAN_VIEW_FINANCIAL_DATA","CAN_MANAGE_PERMISSIONS","CAN_REPLY_TO_REVIEWS","CAN_MANAGE_PUBLIC_APKS","CAN_MANAGE_TRACK_APKS","CAN_MANAGE_TRACK_USERS","CAN_MANAGE_PUBLIC_LISTING","CAN_MANAGE_DRAFT_APPS","CAN_MANAGE_ORDERS","CAN_MANAGE_APP_CONTENT","CAN_VIEW_NON_FINANCIAL_DATA","CAN_VIEW_APP_QUALITY","CAN_MANAGE_DEEPLINKS"],"type":"string"},"type":"array"},"name":{"description":"Required. Resource name for this grant, following the pattern \"developers/{developer}/users/{email}/grants/{package_name}\". If this grant is for a draft app, the app ID will be used in this resource name instead of the package name.","type":"string"},"packageName":{"description":"Immutable. The package name of the app. This will be empty for draft apps.","type":"string"}},"type":"object"},"readOnly":true,"type":"array"},"name":{"description":"Required. Resource name for this user, following the pattern \"developers/{developer}/users/{email}\".","type":"string"},"partial":{"description":"Output only. Whether there are more permissions for the user that are not represented here. This can happen if the caller does not have permission to manage all apps in the account. This is also `true` if this user is the account owner. If this field is `true`, it should be taken as a signal that this user cannot be fully managed via the API. That is, the API caller is not be able to manage all of the permissions this user holds, either because it doesn't know about them or because the user is the account owner.","readOnly":true,"type":"boolean"}},"type":"object"},"parent":{"description":"Required. The developer account to add the user to. Format: developers/{developer}","type":"string"}},"required":["parent","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+parent}/users".to_string(),
                params: vec![
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("users.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_94() -> ToolSpec {
    ToolSpec {
            name: "users_delete".to_string(),
            description: "Removes all access for the user to the given developer account.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The name of the user to delete. Format: developers/{developer}/users/{email}","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("users.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_95() -> ToolSpec {
    ToolSpec {
            name: "appstorecatalog_recentappviews_get".to_string(),
            description: "Returns metadata about a recently updated app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. The package name of the app store on behalf of which the request is made.","type":"string"},"playAppPackageName":{"description":"Required. The package name of the requested Play app.","type":"string"}},"required":["appStorePackageName","playAppPackageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstorecatalog/{appStorePackageName}/recentAppViews/{playAppPackageName}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "playAppPackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appstorecatalog.recentappviews.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_96() -> ToolSpec {
    ToolSpec {
            name: "appstorecatalog_recentupdateevents_list".to_string(),
            description: "Lists update events for eligible apps in the given time range.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appStorePackageName":{"description":"Required. The package name of the app store on behalf of which the request is made.","type":"string"},"endTime":{"description":"Required. The end time of the range (exclusive).","format":"date-time","type":"string"},"pageSize":{"description":"Optional. The maximum number of update events to return. The service may return fewer than this value. If unspecified, at most 100 update events will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `ListRecentUpdateEvents` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `ListRecentUpdateEvents` must match the call that provided the page token.","type":"string"},"startTime":{"description":"Required. The start time of the range (inclusive).","format":"date-time","type":"string"}},"required":["appStorePackageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/appstorecatalog/{appStorePackageName}/recentUpdateEvents".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "endTime".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "startTime".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "appStorePackageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("appstorecatalog.recentupdateevents.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_97() -> ToolSpec {
    ToolSpec {
            name: "applications_dataSafety".to_string(),
            description: "Writes the Safety Labels declaration of an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to update Safety Labels of an app.","properties":{"safetyLabels":{"description":"Required. Contents of the CSV file containing Data Safety responses. For the format of this file, see the Help Center documentation at https://support.google.com/googleplay/android-developer/answer/10787469?#zippy=%2Cunderstand-the-csv-format To download an up to date template, follow the steps at https://support.google.com/googleplay/android-developer/answer/10787469?#zippy=%2Cexport-to-a-csv-file","type":"string"}},"type":"object"},"packageName":{"description":"Required. Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/dataSafety".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("applications.dataSafety".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_98() -> ToolSpec {
    ToolSpec {
            name: "applications_tracks_releases_list".to_string(),
            description: "Returns the list of all releases for a given track. This excludes any releases that are obsolete.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"parent":{"description":"Required. The parent track, which owns this collection of releases. Format: applications/{package_name}/tracks/{track}","type":"string"}},"required":["parent"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+parent}/releases".to_string(),
                params: vec![
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("applications.tracks.releases.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_99() -> ToolSpec {
    ToolSpec {
            name: "applications_deviceTierConfigs_list".to_string(),
            description: "Returns created device tier configs, ordered by descending creation time.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"pageSize":{"description":"The maximum number of device tier configs to return. The service may return fewer than this value. If unspecified, at most 10 device tier configs will be returned. The maximum value for this field is 100; values above 100 will be coerced to 100. Device tier configs will be ordered by descending creation time.","format":"int32","type":"integer"},"pageToken":{"description":"A page token, received from a previous `ListDeviceTierConfigs` call. Provide this to retrieve the subsequent page.","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/deviceTierConfigs".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("applications.deviceTierConfigs.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_100() -> ToolSpec {
    ToolSpec {
            name: "applications_deviceTierConfigs_get".to_string(),
            description: "Returns a particular device tier config.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"deviceTierConfigId":{"description":"Required. Id of an existing device tier config.","format":"int64","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","deviceTierConfigId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/deviceTierConfigs/{deviceTierConfigId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "deviceTierConfigId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("applications.deviceTierConfigs.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_101() -> ToolSpec {
    ToolSpec {
            name: "applications_deviceTierConfigs_create".to_string(),
            description: "Creates a new device tier config for an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"allowUnknownDevices":{"description":"Whether the service should accept device IDs that are unknown to Play's device catalog.","type":"boolean"},"body":{"description":"Configuration describing device targeting criteria for the content of an app.","properties":{"deviceGroups":{"description":"Definition of device groups for the app.","items":{"description":"A group of devices. A group is defined by a set of device selectors. A device belongs to the group if it matches any selector (logical OR).","properties":{"deviceSelectors":{"description":"Device selectors for this group. A device matching any of the selectors is included in this group.","items":{"description":"Selector for a device group. A selector consists of a set of conditions on the device that should all match (logical AND) to determine a device group eligibility. For instance, if a selector specifies RAM conditions, device model inclusion and device model exclusion, a device is considered to match if: device matches RAM conditions AND device matches one of the included device models AND device doesn't match excluded device models","properties":{"deviceRam":{"description":"Conditions about a device's RAM capabilities.","properties":{"maxBytes":{"description":"Maximum RAM in bytes (bound excluded).","format":"int64","type":"string"},"minBytes":{"description":"Minimum RAM in bytes (bound included).","format":"int64","type":"string"}},"type":"object"},"excludedDeviceIds":{"description":"Device models excluded by this selector, even if they match all other conditions.","items":{"description":"Identifier of a device.","properties":{"buildBrand":{"description":"Value of Build.BRAND.","type":"string"},"buildDevice":{"description":"Value of Build.DEVICE.","type":"string"}},"type":"object"},"type":"array"},"forbiddenSystemFeatures":{"description":"A device that has any of these system features is excluded by this selector, even if it matches all other conditions.","items":{"description":"Representation of a system feature.","properties":{"name":{"description":"The name of the feature.","type":"string"}},"type":"object"},"type":"array"},"includedDeviceIds":{"description":"Device models included by this selector.","items":{"description":"Identifier of a device.","properties":{"buildBrand":{"description":"Value of Build.BRAND.","type":"string"},"buildDevice":{"description":"Value of Build.DEVICE.","type":"string"}},"type":"object"},"type":"array"},"requiredSystemFeatures":{"description":"A device needs to have all these system features to be included by the selector.","items":{"description":"Representation of a system feature.","properties":{"name":{"description":"The name of the feature.","type":"string"}},"type":"object"},"type":"array"},"systemOnChips":{"description":"Optional. The SoCs included by this selector. Only works for Android S+ devices.","items":{"description":"Representation of a System-on-Chip (SoC) of an Android device. Can be used to target S+ devices.","properties":{"manufacturer":{"description":"Required. The designer of the SoC, eg. \"Google\" Value of build property \"ro.soc.manufacturer\" https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER Required.","type":"string"},"model":{"description":"Required. The model of the SoC, eg. \"Tensor\" Value of build property \"ro.soc.model\" https://developer.android.com/reference/android/os/Build#SOC_MODEL Required.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"type":"array"},"name":{"description":"The name of the group.","type":"string"}},"type":"object"},"type":"array"},"deviceTierConfigId":{"description":"Output only. The device tier config ID.","format":"int64","readOnly":true,"type":"string"},"deviceTierSet":{"description":"A set of device tiers. A tier set determines what variation of app content gets served to a specific device, for device-targeted content. You should assign a priority level to each tier, which determines the ordering by which they are evaluated by Play. See the documentation of DeviceTier.level for more details.","properties":{"deviceTiers":{"description":"Device tiers belonging to the set.","items":{"description":"A single device tier. Devices matching any of the device groups in device_group_names are considered to match the tier.","properties":{"deviceGroupNames":{"description":"Groups of devices included in this tier. These groups must be defined explicitly under device_groups in this configuration.","items":{"type":"string"},"type":"array"},"level":{"description":"The priority level of the tier. Tiers are evaluated in descending order of level: the highest level tier has the highest priority. The highest tier matching a given device is selected for that device. You should use a contiguous range of levels for your tiers in a tier set; tier levels in a tier set must be unique. For instance, if your tier set has 4 tiers (including the global fallback), you should define tiers 1, 2 and 3 in this configuration. Note: tier 0 is implicitly defined as a global fallback and selected for devices that don't match any of the tiers explicitly defined here. You mustn't define level 0 explicitly in this configuration.","format":"int32","type":"integer"}},"type":"object"},"type":"array"}},"type":"object"},"userCountrySets":{"description":"Definition of user country sets for the app.","items":{"description":"A set of user countries. A country set determines what variation of app content gets served to a specific location.","properties":{"countryCodes":{"description":"List of country codes representing countries. A Country code is represented in ISO 3166 alpha-2 format. For Example:- \"IT\" for Italy, \"GE\" for Georgia.","items":{"type":"string"},"type":"array"},"name":{"description":"Country set name.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/deviceTierConfigs".to_string(),
                params: vec![
                    ParamBinding {
                        name: "allowUnknownDevices".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("applications.deviceTierConfigs.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_102() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptionsv2_get".to_string(),
            description: "Get metadata about a subscription".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"The package of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"token":{"description":"Required. The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["token","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptionsv2/tokens/{token}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptionsv2.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_103() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptionsv2_defer".to_string(),
            description: "Defers the renewal of a subscription.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the v2 purchases.subscriptions.defer API.","properties":{"deferralContext":{"description":"Deferral context of the purchases.subscriptionsv2.defer API.","properties":{"deferDuration":{"description":"Required. The duration by which all subscription items should be deferred.","type":"string"},"etag":{"description":"Required. The API will fail if the etag does not match the latest etag for this subscription. The etag is retrieved from purchases.subscriptionsv2.get: https://developers.google.com/android-publisher/api-ref/rest/v3/purchases.subscriptionsv2/get","type":"string"},"validateOnly":{"description":"If set to \"true\", the request is a dry run to validate the effect of Defer, the subscription would not be impacted.","type":"boolean"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. The package of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"token":{"description":"Required. The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["packageName","token","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptionsv2/tokens/{token}:defer".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptionsv2.defer".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_104() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptionsv2_revoke".to_string(),
            description: "Revoke a subscription purchase for the user.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the purchases.subscriptionsv2.revoke API.","properties":{"revocationContext":{"description":"Revocation context of the purchases.subscriptionsv2.revoke API.","properties":{"fullRefund":{"description":"Used to determine if the refund type in the RevocationContext is a full refund.","properties":{},"type":"object"},"itemBasedRefund":{"description":"Used to determine what specific item to revoke in a subscription with multiple items.","properties":{"productId":{"description":"Required. If the subscription is a subscription with add-ons, the product id of the subscription item to revoke.","type":"string"}},"type":"object"},"proratedRefund":{"description":"Used to determine if the refund type in the RevocationContext is a prorated refund.","properties":{},"type":"object"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. The package of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"token":{"description":"Required. The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["packageName","token","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptionsv2/tokens/{token}:revoke".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptionsv2.revoke".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_105() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptionsv2_cancel".to_string(),
            description: "Cancel a subscription purchase for the user.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the purchases.subscriptionsv2.cancel API.","properties":{"cancellationContext":{"description":"Cancellation context of the purchases.subscriptionsv2.cancel API.","properties":{"cancellationType":{"description":"Required. The type of cancellation for the purchased subscription.","enum":["CANCELLATION_TYPE_UNSPECIFIED","USER_REQUESTED_STOP_RENEWALS","DEVELOPER_REQUESTED_STOP_PAYMENTS"],"type":"string"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. The package of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"token":{"description":"Required. The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["packageName","token","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptionsv2/tokens/{token}:cancel".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptionsv2.cancel".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_106() -> ToolSpec {
    ToolSpec {
            name: "purchases_voidedpurchases_list".to_string(),
            description: "Lists the purchases that were canceled, refunded or charged-back.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"endTime":{"description":"The time, in milliseconds since the Epoch, of the newest voided purchase that you want to see in the response. The value of this parameter cannot be greater than the current time and is ignored if a pagination token is set. Default value is current time. Note: This filter is applied on the time at which the record is seen as voided by our systems and not the actual voided time returned in the response.","format":"int64","type":"string"},"includeQuantityBasedPartialRefund":{"description":"Optional. Whether to include voided purchases of quantity-based partial refunds, which are applicable only to multi-quantity purchases. If true, additional voided purchases may be returned with voidedQuantity that indicates the refund quantity of a quantity-based partial refund. The default value is false.","type":"boolean"},"maxResults":{"description":"Defines how many results the list operation should return. The default number depends on the resource collection.","format":"int64","type":"integer"},"packageName":{"description":"The package name of the application for which voided purchases need to be returned (for example, 'com.some.thing').","type":"string"},"startIndex":{"description":"Defines the index of the first element to return. This can only be used if indexed paging is enabled.","format":"int64","type":"integer"},"startTime":{"description":"The time, in milliseconds since the Epoch, of the oldest voided purchase that you want to see in the response. The value of this parameter cannot be older than 30 days and is ignored if a pagination token is set. Default value is current time minus 30 days. Note: This filter is applied on the time at which the record is seen as voided by our systems and not the actual voided time returned in the response.","format":"int64","type":"string"},"token":{"description":"Defines the token of the page to return, usually taken from TokenPagination. This can only be used if token paging is enabled.","type":"string"},"type":{"description":"The type of voided purchases that you want to see in the response. Possible values are: 0. Only voided in-app product purchases will be returned in the response. This is the default value. 1. Both voided in-app purchases and voided subscription purchases will be returned in the response. Note: Before requesting to receive voided subscription purchases, you must switch to use orderId in the response which uniquely identifies one-time purchases and subscriptions. Otherwise, you will receive multiple subscription orders with the same PurchaseToken, because subscription renewal orders share the same PurchaseToken.","format":"int32","type":"integer"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/voidedpurchases".to_string(),
                params: vec![
                    ParamBinding {
                        name: "includeQuantityBasedPartialRefund".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "maxResults".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "startIndex".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "startTime".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "endTime".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "type".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.voidedpurchases.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_107() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptions_defer".to_string(),
            description: "Deprecated: Use purchases.subscriptionsv2.defer instead. Defers a user's subscription purchase until a specified future expiration time.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the purchases.subscriptions.defer API.","properties":{"deferralInfo":{"description":"A SubscriptionDeferralInfo contains the data needed to defer a subscription purchase to a future expiry time.","properties":{"desiredExpiryTimeMillis":{"description":"The desired next expiry time to assign to the subscription, in milliseconds since the Epoch. The given time must be later/greater than the current expiry time for the subscription.","format":"int64","type":"string"},"expectedExpiryTimeMillis":{"description":"The expected expiry time for the subscription. If the current expiry time for the subscription is not the value specified here, the deferral will not occur.","format":"int64","type":"string"}},"type":"object"}},"type":"object"},"packageName":{"description":"The package name of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"subscriptionId":{"description":"The purchased subscription ID (for example, 'monthly001').","type":"string"},"token":{"description":"The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["subscriptionId","packageName","token","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptions/{subscriptionId}/tokens/{token}:defer".to_string(),
                params: vec![
                    ParamBinding {
                        name: "subscriptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptions.defer".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_108() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptions_cancel".to_string(),
            description: "Deprecated: Use purchases.subscriptionsv2.cancel instead. Cancels a user's subscription purchase. The subscription remains valid until its expiration time. Newer version is available at purchases.subscriptionsv2.cancel for better client library support.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"The package name of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"subscriptionId":{"description":"Note: Since May 21, 2025, subscription_id is not required, and not recommended for subscription with add-ons. The purchased subscription ID (for example, 'monthly001').","type":"string"},"token":{"description":"The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["subscriptionId","packageName","token"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptions/{subscriptionId}/tokens/{token}:cancel".to_string(),
                params: vec![
                    ParamBinding {
                        name: "subscriptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptions.cancel".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_109() -> ToolSpec {
    ToolSpec {
            name: "purchases_subscriptions_acknowledge".to_string(),
            description: "Acknowledges a subscription purchase.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the purchases.subscriptions.acknowledge API.","properties":{"developerPayload":{"description":"Payload to attach to the purchase.","type":"string"},"externalAccountIds":{"description":"User account identifier in your app.","properties":{"obfuscatedAccountId":{"description":"Optional. Specifies an optional obfuscated string that is uniquely associated with the purchaser's user account in your app. If you pass this value, Google Play can use it to detect irregular activity. Do not use this field to store any Personally Identifiable Information (PII) such as emails in cleartext. Attempting to store PII in this field will result in purchases being blocked. Google Play recommends that you use either encryption or a one-way hash to generate an obfuscated identifier to send to Google Play. This identifier is limited to 64 characters. This field can only be set for resubscription purchases. See https://developer.android.com/reference/com/android/billingclient/api/BillingFlowParams.Builder#setobfuscatedaccountid to set this field for purchases made using the standard in-app billing flow.","type":"string"},"obfuscatedProfileId":{"description":"Optional. Specifies an optional obfuscated string that is uniquely associated with the purchaser's user profile in your app. If you pass this value, Google Play can use it to detect irregular activity. Do not use this field to store any Personally Identifiable Information (PII) such as emails in cleartext. Attempting to store PII in this field will result in purchases being blocked. Google Play recommends that you use either encryption or a one-way hash to generate an obfuscated identifier to send to Google Play. This identifier is limited to 64 characters. This field can only be set for resubscription purchases. See https://developer.android.com/reference/com/android/billingclient/api/BillingFlowParams.Builder#setobfuscatedprofileid to set this field for purchases made using the standard in-app billing flow.","type":"string"}},"type":"object"}},"type":"object"},"packageName":{"description":"The package name of the application for which this subscription was purchased (for example, 'com.some.thing').","type":"string"},"subscriptionId":{"description":"Note: Since May 21, 2025, subscription_id is not required, and not recommended for subscription with add-ons. The purchased subscription ID (for example, 'monthly001').","type":"string"},"token":{"description":"The token provided to the user's device when the subscription was purchased.","type":"string"}},"required":["packageName","token","subscriptionId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/subscriptions/{subscriptionId}/tokens/{token}:acknowledge".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "subscriptionId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.subscriptions.acknowledge".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_110() -> ToolSpec {
    ToolSpec {
            name: "purchases_products_get".to_string(),
            description: "Checks the purchase and consumption status of an inapp item.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"The package name of the application the inapp product was sold in (for example, 'com.some.thing').","type":"string"},"productId":{"description":"The inapp product SKU (for example, 'com.some.thing.inapp1').","type":"string"},"token":{"description":"The token provided to the user's device when the inapp product was purchased.","type":"string"}},"required":["productId","packageName","token"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/products/{productId}/tokens/{token}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.products.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_111() -> ToolSpec {
    ToolSpec {
            name: "purchases_products_consume".to_string(),
            description: "Consumes a purchase for an inapp item.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"The package name of the application the inapp product was sold in (for example, 'com.some.thing').","type":"string"},"productId":{"description":"The inapp product SKU (for example, 'com.some.thing.inapp1').","type":"string"},"token":{"description":"The token provided to the user's device when the inapp product was purchased.","type":"string"}},"required":["token","packageName","productId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/products/{productId}/tokens/{token}:consume".to_string(),
                params: vec![
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.products.consume".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_112() -> ToolSpec {
    ToolSpec {
            name: "purchases_products_acknowledge".to_string(),
            description: "Acknowledges a purchase of an inapp item.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the product.purchases.acknowledge API.","properties":{"developerPayload":{"description":"Payload to attach to the purchase.","type":"string"}},"type":"object"},"packageName":{"description":"The package name of the application the inapp product was sold in (for example, 'com.some.thing').","type":"string"},"productId":{"description":"The inapp product SKU (for example, 'com.some.thing.inapp1').","type":"string"},"token":{"description":"The token provided to the user's device when the inapp product was purchased.","type":"string"}},"required":["productId","token","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/products/{productId}/tokens/{token}:acknowledge".to_string(),
                params: vec![
                    ParamBinding {
                        name: "productId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.products.acknowledge".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_113() -> ToolSpec {
    ToolSpec {
            name: "purchases_productsv2_getproductpurchasev2".to_string(),
            description: "Checks the purchase and consumption status of an inapp item.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"The package name of the application the inapp product was sold in (for example, 'com.some.thing').","type":"string"},"token":{"description":"The token provided to the user's device when the inapp product was purchased.","type":"string"}},"required":["packageName","token"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/purchases/productsv2/tokens/{token}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("purchases.productsv2.getproductpurchasev2".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_114() -> ToolSpec {
    ToolSpec {
            name: "reviews_reply".to_string(),
            description: "Replies to a single review, or updates an existing reply.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to reply to review or update existing reply.","properties":{"replyText":{"description":"The text to set as the reply. Replies of more than approximately 350 characters will be rejected. HTML tags will be stripped.","type":"string"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"},"reviewId":{"description":"Unique identifier for a review.","type":"string"}},"required":["reviewId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/reviews/{reviewId}:reply".to_string(),
                params: vec![
                    ParamBinding {
                        name: "reviewId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("reviews.reply".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_115() -> ToolSpec {
    ToolSpec {
            name: "reviews_list".to_string(),
            description: "Lists all reviews.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"maxResults":{"description":"How many results the list operation should return.","format":"int64","type":"integer"},"packageName":{"description":"Package name of the app.","type":"string"},"startIndex":{"description":"The index of the first element to return.","format":"int64","type":"integer"},"token":{"description":"Pagination token. If empty, list starts at the first review.","type":"string"},"translationLanguage":{"description":"Language localization code.","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/reviews".to_string(),
                params: vec![
                    ParamBinding {
                        name: "translationLanguage".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "startIndex".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "maxResults".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("reviews.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_116() -> ToolSpec {
    ToolSpec {
            name: "reviews_get".to_string(),
            description: "Gets a single review.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"reviewId":{"description":"Unique identifier for a review.","type":"string"},"translationLanguage":{"description":"Language localization code.","type":"string"}},"required":["packageName","reviewId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/reviews/{reviewId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "translationLanguage".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "reviewId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("reviews.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_117() -> ToolSpec {
    ToolSpec {
            name: "grants_create".to_string(),
            description: "Grant access for a user to the given package.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"An access grant resource.","properties":{"appLevelPermissions":{"description":"The permissions granted to the user for this app.","items":{"enum":["APP_LEVEL_PERMISSION_UNSPECIFIED","CAN_ACCESS_APP","CAN_VIEW_FINANCIAL_DATA","CAN_MANAGE_PERMISSIONS","CAN_REPLY_TO_REVIEWS","CAN_MANAGE_PUBLIC_APKS","CAN_MANAGE_TRACK_APKS","CAN_MANAGE_TRACK_USERS","CAN_MANAGE_PUBLIC_LISTING","CAN_MANAGE_DRAFT_APPS","CAN_MANAGE_ORDERS","CAN_MANAGE_APP_CONTENT","CAN_VIEW_NON_FINANCIAL_DATA","CAN_VIEW_APP_QUALITY","CAN_MANAGE_DEEPLINKS"],"type":"string"},"type":"array"},"name":{"description":"Required. Resource name for this grant, following the pattern \"developers/{developer}/users/{email}/grants/{package_name}\". If this grant is for a draft app, the app ID will be used in this resource name instead of the package name.","type":"string"},"packageName":{"description":"Immutable. The package name of the app. This will be empty for draft apps.","type":"string"}},"type":"object"},"parent":{"description":"Required. The user which needs permission. Format: developers/{developer}/users/{user}","type":"string"}},"required":["parent","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+parent}/grants".to_string(),
                params: vec![
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("grants.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_118() -> ToolSpec {
    ToolSpec {
            name: "grants_delete".to_string(),
            description: "Removes all access for the user to the given package or developer account.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The name of the grant to delete. Format: developers/{developer}/users/{email}/grants/{package_name}","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("grants.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_119() -> ToolSpec {
    ToolSpec {
            name: "grants_patch".to_string(),
            description: "Updates access for the user to the given package.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"An access grant resource.","properties":{"appLevelPermissions":{"description":"The permissions granted to the user for this app.","items":{"enum":["APP_LEVEL_PERMISSION_UNSPECIFIED","CAN_ACCESS_APP","CAN_VIEW_FINANCIAL_DATA","CAN_MANAGE_PERMISSIONS","CAN_REPLY_TO_REVIEWS","CAN_MANAGE_PUBLIC_APKS","CAN_MANAGE_TRACK_APKS","CAN_MANAGE_TRACK_USERS","CAN_MANAGE_PUBLIC_LISTING","CAN_MANAGE_DRAFT_APPS","CAN_MANAGE_ORDERS","CAN_MANAGE_APP_CONTENT","CAN_VIEW_NON_FINANCIAL_DATA","CAN_VIEW_APP_QUALITY","CAN_MANAGE_DEEPLINKS"],"type":"string"},"type":"array"},"name":{"description":"Required. Resource name for this grant, following the pattern \"developers/{developer}/users/{email}/grants/{package_name}\". If this grant is for a draft app, the app ID will be used in this resource name instead of the package name.","type":"string"},"packageName":{"description":"Immutable. The package name of the app. This will be empty for draft apps.","type":"string"}},"type":"object"},"name":{"description":"Required. Resource name for this grant, following the pattern \"developers/{developer}/users/{email}/grants/{package_name}\". If this grant is for a draft app, the app ID will be used in this resource name instead of the package name.","type":"string"},"updateMask":{"description":"Optional. The list of fields to be updated.","type":"string"}},"required":["name","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "updateMask".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("grants.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_120() -> ToolSpec {
    ToolSpec {
            name: "externaltransactions_getexternaltransaction".to_string(),
            description: "Gets an existing external transaction.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The name of the external transaction to retrieve. Format: applications/{package_name}/externalTransactions/{external_transaction}","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("externaltransactions.getexternaltransaction".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_121() -> ToolSpec {
    ToolSpec {
            name: "externaltransactions_createexternaltransaction".to_string(),
            description: "Creates a new external transaction.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"The details of an external transaction.","properties":{"createTime":{"description":"Output only. The time when this transaction was created. This is the time when Google was notified of the transaction.","format":"date-time","readOnly":true,"type":"string"},"currentPreTaxAmount":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"currentTaxAmount":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"externalContentLinkDetails":{"description":"Reporting details unique to the external content link program.","properties":{"externalAppCategory":{"description":"Optional. The category of the downlaoded app. This must match the category provided in Play Console during the external app verification process. Only required for app installs.","enum":["EXTERNAL_CONTENT_APP_CATEGORY_UNSPECIFIED","APP","GAME"],"type":"string"},"installedAppPackage":{"description":"Optional. The package name of the app downloaded through this transaction. Only required for app installs.","type":"string"},"linkType":{"description":"Required. The type content being reported by this transaction.","enum":["EXTERNAL_CONTENT_LINK_TYPE_UNSPECIFIED","LINK_TO_DIGITAL_CONTENT_OFFER","LINK_TO_APP_DOWNLOAD"],"type":"string"}},"type":"object"},"externalOfferDetails":{"description":"Reporting details unique to the external offers program.","properties":{"appDownloadEventExternalTransactionId":{"description":"Optional. The external transaction id associated with the app download event through an external link. Required when reporting transactions made in externally installed apps.","type":"string"},"installedAppCategory":{"description":"Optional. The category of the downloaded app though this transaction. This must match the category provided in Play Console during the external app verification process. Only required for app downloads.","enum":["EXTERNAL_OFFER_APP_CATEGORY_UNSPECIFIED","APP","GAME"],"type":"string"},"installedAppPackage":{"description":"Optional. The package name of the app downloaded through this transaction. Required when link_type is LINK_TO_APP_DOWNLOAD.","type":"string"},"linkType":{"description":"Optional. The type of content being reported by this transaction. Required when reporting app downloads or purchased digital content offers made in app installed through Google Play.","enum":["EXTERNAL_OFFER_LINK_TYPE_UNSPECIFIED","LINK_TO_DIGITAL_CONTENT_OFFER","LINK_TO_APP_DOWNLOAD"],"type":"string"}},"type":"object"},"externalTransactionId":{"description":"Output only. The id of this transaction. All transaction ids under the same package name must be unique. Set when creating the external transaction.","readOnly":true,"type":"string"},"oneTimeTransaction":{"description":"Represents a one-time transaction.","properties":{"externalTransactionToken":{"description":"Input only. Provided during the call to Create. Retrieved from the client when the alternative billing flow is launched.","type":"string"}},"type":"object"},"originalPreTaxAmount":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"originalTaxAmount":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"packageName":{"description":"Output only. The resource name of the external transaction. The package name of the application the inapp products were sold (for example, 'com.some.app').","readOnly":true,"type":"string"},"recurringTransaction":{"description":"Represents a transaction that is part of a recurring series of payments. This can be a subscription or a one-time product with multiple payments (such as preorder).","properties":{"externalSubscription":{"description":"Details of an external subscription.","properties":{"subscriptionType":{"description":"Required. The type of the external subscription.","enum":["SUBSCRIPTION_TYPE_UNSPECIFIED","RECURRING","PREPAID"],"type":"string"}},"type":"object"},"externalTransactionToken":{"description":"Input only. Provided during the call to Create. Retrieved from the client when the alternative billing flow is launched. Required only for the initial purchase.","type":"string"},"initialExternalTransactionId":{"description":"The external transaction id of the first transaction of this recurring series of transactions. For example, for a subscription this would be the transaction id of the first payment. Required when creating recurring external transactions.","type":"string"},"migratedTransactionProgram":{"description":"Input only. Provided during the call to Create. Must only be used when migrating a subscription from manual monthly reporting to automated reporting.","enum":["EXTERNAL_TRANSACTION_PROGRAM_UNSPECIFIED","USER_CHOICE_BILLING","ALTERNATIVE_BILLING_ONLY"],"type":"string"},"otherRecurringProduct":{"description":"Details of a recurring external transaction product which doesn't belong to any other more specific category.","properties":{},"type":"object"}},"type":"object"},"testPurchase":{"description":"Represents a transaction performed using a test account. These transactions will not be charged by Google.","properties":{},"type":"object"},"transactionProgramCode":{"description":"Optional. The transaction program code, used to help determine service fee for eligible apps participating in partner programs. Developers participating in the Play Media Experience Program (https://play.google.com/console/about/programs/mediaprogram/) must provide the program code when reporting alternative billing transactions. If you are an eligible developer, please contact your BDM for more information on how to set this field. Note: this field can not be used for external offers transactions.","format":"int32","type":"integer"},"transactionState":{"description":"Output only. The current state of the transaction.","enum":["TRANSACTION_STATE_UNSPECIFIED","TRANSACTION_REPORTED","TRANSACTION_CANCELED"],"readOnly":true,"type":"string"},"transactionTime":{"description":"Required. The time when the transaction was completed.","format":"date-time","type":"string"},"userTaxAddress":{"description":"User's address for the external transaction.","properties":{"administrativeArea":{"description":"Optional. Top-level administrative subdivision of the country/region. Only required for transactions in India. Valid values are \"ANDAMAN AND NICOBAR ISLANDS\", \"ANDHRA PRADESH\", \"ARUNACHAL PRADESH\", \"ASSAM\", \"BIHAR\", \"CHANDIGARH\", \"CHHATTISGARH\", \"DADRA AND NAGAR HAVELI\", \"DADRA AND NAGAR HAVELI AND DAMAN AND DIU\", \"DAMAN AND DIU\", \"DELHI\", \"GOA\", \"GUJARAT\", \"HARYANA\", \"HIMACHAL PRADESH\", \"JAMMU AND KASHMIR\", \"JHARKHAND\", \"KARNATAKA\", \"KERALA\", \"LADAKH\", \"LAKSHADWEEP\", \"MADHYA PRADESH\", \"MAHARASHTRA\", \"MANIPUR\", \"MEGHALAYA\", \"MIZORAM\", \"NAGALAND\", \"ODISHA\", \"PUDUCHERRY\", \"PUNJAB\", \"RAJASTHAN\", \"SIKKIM\", \"TAMIL NADU\", \"TELANGANA\", \"TRIPURA\", \"UTTAR PRADESH\", \"UTTARAKHAND\", and \"WEST BENGAL\".","type":"string"},"regionCode":{"description":"Required. Two letter region code based on ISO-3166-1 Alpha-2 (UN region codes).","type":"string"}},"type":"object"}},"type":"object"},"externalTransactionId":{"description":"Required. The id to use for the external transaction. Must be unique across all other transactions for the app. This value should be 1-63 characters and valid characters are /a-zA-Z0-9_-/. Do not use this field to store any Personally Identifiable Information (PII) such as emails. Attempting to store PII in this field may result in requests being blocked.","type":"string"},"parent":{"description":"Required. The parent resource where this external transaction will be created. Format: applications/{package_name}","type":"string"}},"required":["parent","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+parent}/externalTransactions".to_string(),
                params: vec![
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "externalTransactionId".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("externaltransactions.createexternaltransaction".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_122() -> ToolSpec {
    ToolSpec {
            name: "externaltransactions_refundexternaltransaction".to_string(),
            description: "Refunds or partially refunds an existing external transaction.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"A request to refund an existing external transaction.","properties":{"fullRefund":{"description":"A full refund of the remaining amount of a transaction.","properties":{},"type":"object"},"partialRefund":{"description":"A partial refund of a transaction.","properties":{"refundId":{"description":"Required. A unique id distinguishing this partial refund. If the refund is successful, subsequent refunds with the same id will fail. Must be unique across refunds for one individual transaction.","type":"string"},"refundPreTaxAmount":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"}},"type":"object"},"refundTime":{"description":"Required. The time that the transaction was refunded.","format":"date-time","type":"string"}},"type":"object"},"name":{"description":"Required. The name of the external transaction that will be refunded. Format: applications/{package_name}/externalTransactions/{external_transaction}","type":"string"}},"required":["name","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/{+name}:refund".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("externaltransactions.refundexternaltransaction".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_123() -> ToolSpec {
    ToolSpec {
            name: "internalappsharingartifacts_uploadbundle".to_string(),
            description: "Uploads an app bundle to internal app sharing. If you are using the Google API client libraries, please increase the timeout of the http request before calling this endpoint (a timeout of 2 minutes is recommended). See [Timeouts and Errors](https://developers.google.com/api-client-library/java/google-api-java-client/errors) for an example in java.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/internalappsharing/{packageName}/artifacts/bundle".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/internalappsharing/{packageName}/artifacts/bundle".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
                ],
                max_size: Some(10737418240),
            }),
        }),
            hints: ToolHints {
                title: Some("internalappsharingartifacts.uploadbundle".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_124() -> ToolSpec {
    ToolSpec {
            name: "internalappsharingartifacts_uploadapk".to_string(),
            description: "Uploads an APK to internal app sharing. If you are using the Google API client libraries, please increase the timeout of the http request before calling this endpoint (a timeout of 2 minutes is recommended). See [Timeouts and Errors](https://developers.google.com/api-client-library/java/google-api-java-client/errors) for an example in java.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"mediaContentType":{"description":"Content type; must match an accepted media type.","maxLength":200,"minLength":3,"type":"string"},"mediaFile":{"description":"Path relative to the configured MCP media root.","maxLength":255,"minLength":1,"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","mediaFile"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/internalappsharing/{packageName}/artifacts/apk".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: Some(MediaUploadOperation {
                path_template: "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/internalappsharing/{packageName}/artifacts/apk".to_string(),
                accepted_content_types: vec![
"application/octet-stream".to_string(),
"application/vnd.android.package-archive".to_string(),
                ],
                max_size: Some(1073741824),
            }),
        }),
            hints: ToolHints {
                title: Some("internalappsharingartifacts.uploadapk".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_125() -> ToolSpec {
    ToolSpec {
            name: "orders_refund".to_string(),
            description: "Refunds a user's subscription or in-app purchase order. Orders older than 3 years cannot be refunded.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"orderId":{"description":"The order ID provided to the user when the subscription or in-app order was purchased.","type":"string"},"packageName":{"description":"The package name of the application for which this subscription or in-app item was purchased (for example, 'com.some.thing').","type":"string"},"revoke":{"description":"Whether to revoke the purchased item. If set to true, access to the subscription or in-app item will be terminated immediately. If the item is a recurring subscription, all future payments will also be terminated. Consumed in-app items need to be handled by developer's app. (optional).","type":"boolean"}},"required":["packageName","orderId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/orders/{orderId}:refund".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "orderId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "revoke".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("orders.refund".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_126() -> ToolSpec {
    ToolSpec {
            name: "orders_reviewrefund".to_string(),
            description: "Provide refund preference and purchase usage for a chargeback request".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request for the orders.reviewrefund API.","properties":{"consumptionPercentageMilliunits":{"description":"Optional. Percentage of the In-App purchase the customer consumed, in milliunits. Minimum: 0 Maximum: 100,000. For paid apps, this can be omitted. Example : 45200 represents 45.2%.","format":"int32","type":"integer"},"consumptionUsageEvents":{"description":"Optional. List of events, each representing an instance where the user consumed or used the purchased item or service. Lists with over 1000 items will be rejected.","items":{"description":"List of events, each representing an instance where the user consumed or used the purchased item or service.","properties":{"consumptionItemDescription":{"description":"Optional. Free form text that allows developers to provide more info on the item consumed. Maximum length is 5000 characters.","type":"string"},"consumptionTime":{"description":"Optional. Time when the user consumed, used, downloaded, opened, or streamed the content.","format":"date-time","type":"string"},"ipAddress":{"description":"Optional. The IP address from which the consumption occurred.","type":"string"},"location":{"description":"Coarse Geographic location details for where the consumption happened.","properties":{"administrativeArea":{"description":"Optional. Highest administrative subdivision which is used for postal addresses of a country or region. For example, this can be a state, a province, an oblast, or a prefecture. For Spain, this is the province and not the autonomous community (for example, \"Barcelona\" and not \"Catalonia\"). Many countries don't use an administrative area in postal addresses. For example, in Switzerland, this should be left unpopulated.","type":"string"},"locality":{"description":"Optional. Generally refers to the city or town portion of the address. Examples: US city, IT comune, UK post town. In regions of the world where localities are not well defined or do not fit into this structure well, leave `locality` empty.","type":"string"},"regionCode":{"description":"Required. [CLDR region code](https://cldr.unicode.org/) of the country/region of the address. This value is never inferred and you must ensure the value is correct. Example: \"CH\" for Switzerland.","type":"string"},"sublocality":{"description":"Optional. Sublocality of the address. For example, this can be a neighborhood, borough, or district. For most addresses, you can omit this.","type":"string"}},"type":"object"},"obfuscatedAccountId":{"description":"Optional. Obfuscated string that is uniquely associated with the purchaser's user account in the app. https://developer.android.com/reference/com/android/billingclient/api/BillingFlowParams.Builder#setObfuscatedAccountId(java.lang.String)","type":"string"},"obfuscatedProfileId":{"description":"Optional. Obfuscated string that is uniquely associated with the purchaser's user profile in the app. https://developer.android.com/reference/com/android/billingclient/api/BillingFlowParams.Builder#setObfuscatedProfileId(java.lang.String)","type":"string"}},"type":"object"},"type":"array"},"pendingRefundToken":{"description":"Required. The pending refund token included in the pending refund review notification.","type":"string"},"refundPreference":{"description":"Required. Indicates your preference, based on your operational logic, as to whether the Play Store should grant the refund.","enum":["REFUND_PREFERENCE_UNSPECIFIED","DECLINE","APPROVE","NEUTRAL"],"type":"string"},"sampleContentProvided":{"description":"Required. Indicates whether you provided a free sample, trial, or information about the functionality prior to the purchase.","type":"boolean"}},"type":"object"},"orderId":{"description":"Required. The order ID provided to the user when the subscription or in-app order was purchased.","type":"string"},"packageName":{"description":"Required. The package name of the application for which this subscription or in-app item was purchased (for example, 'com.some.thing').","type":"string"}},"required":["packageName","orderId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/orders/{orderId}:reviewrefund".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "orderId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("orders.reviewrefund".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_127() -> ToolSpec {
    ToolSpec {
            name: "orders_batchget".to_string(),
            description: "Get order details for a list of orders.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"orderIds":{"description":"Required. The list of order IDs to retrieve order details for. There must be between 1 and 1000 (inclusive) order IDs per request. If any order ID is not found or does not match the provided package, the entire request will fail with an error. The order IDs must be distinct.","items":{"type":"string"},"type":"array"},"packageName":{"description":"Required. The package name of the application for which this subscription or in-app item was purchased (for example, 'com.some.thing').","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/orders:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "orderIds".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("orders.batchget".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_128() -> ToolSpec {
    ToolSpec {
            name: "orders_get".to_string(),
            description: "Get order details for a single order.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"orderId":{"description":"Required. The order ID provided to the user when the subscription or in-app order was purchased.","type":"string"},"packageName":{"description":"Required. The package name of the application for which this subscription or in-app item was purchased (for example, 'com.some.thing').","type":"string"}},"required":["packageName","orderId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/orders/{orderId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "orderId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("orders.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_129() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_batchDelete".to_string(),
            description: "Deletes in-app products (managed products or subscriptions). Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput. This method should not be used to delete subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to delete multiple in-app products.","properties":{"requests":{"description":"Individual delete requests. At least one request is required. Can contain up to 100 requests. All requests must correspond to different in-app products.","items":{"description":"Request to delete an in-app product.","properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts:batchDelete".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.batchDelete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_130() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_get".to_string(),
            description: "Gets an in-app product, which can be a managed product or a subscription. This method should no longer be used to retrieve subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"required":["packageName","sku"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts/{sku}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "sku".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_131() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_insert".to_string(),
            description: "Creates an in-app product (a managed product or a subscription). This method should no longer be used to create subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"autoConvertMissingPrices":{"description":"If true the prices for all regions targeted by the parent app that don't have a price specified for this in-app product will be auto converted to the target currency based on the default price. Defaults to false.","type":"boolean"},"body":{"description":"An in-app product. The resource for InappproductsService.","properties":{"defaultLanguage":{"description":"Default language of the localized data, as defined by BCP-47. e.g. \"en-US\".","type":"string"},"defaultPrice":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"gracePeriod":{"description":"Grace period of the subscription, specified in ISO 8601 format. Allows developers to give their subscribers a grace period when the payment for the new recurrence period is declined. Acceptable values are P0D (zero days), P3D (three days), P7D (seven days), P14D (14 days), and P30D (30 days).","type":"string"},"listings":{"additionalProperties":{"description":"Store listing of a single in-app product.","properties":{"benefits":{"description":"Localized entitlement benefits for a subscription.","items":{"type":"string"},"type":"array"},"description":{"description":"Description for the store listing.","type":"string"},"title":{"description":"Title for the store listing.","type":"string"}},"type":"object"},"description":"List of localized title and description data. Map key is the language of the localized data, as defined by BCP-47, e.g. \"en-US\".","type":"object"},"managedProductTaxesAndComplianceSettings":{"description":"Details about taxation and legal compliance for managed products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this in-app product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the in-app product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"packageName":{"description":"Package name of the parent app.","type":"string"},"prices":{"additionalProperties":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"description":"Prices per buyer region. None of these can be zero, as in-app products are never free. Map key is region code, as defined by ISO 3166-2.","type":"object"},"purchaseType":{"description":"The type of the product, e.g. a recurring subscription.","enum":["purchaseTypeUnspecified","managedUser","subscription"],"type":"string"},"sku":{"description":"Stock-keeping-unit (SKU) of the product, unique within an app.","type":"string"},"status":{"description":"The status of the product, e.g. whether it's active.","enum":["statusUnspecified","active","inactive"],"type":"string"},"subscriptionPeriod":{"description":"Subscription period, specified in ISO 8601 format. Acceptable values are P1W (one week), P1M (one month), P3M (three months), P6M (six months), and P1Y (one year).","type":"string"},"subscriptionTaxesAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"trialPeriod":{"description":"Trial period, specified in ISO 8601 format. Acceptable values are anything between P7D (seven days) and P999D (999 days).","type":"string"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "autoConvertMissingPrices".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.insert".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_132() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_delete".to_string(),
            description: "Deletes an in-app product (a managed product or a subscription). This method should no longer be used to delete subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"required":["sku","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts/{sku}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "sku".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.delete".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_133() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_list".to_string(),
            description: "Lists all in-app products - both managed products and subscriptions. If an app has a large number of in-app products, the response may be paginated. In this case the response field `tokenPagination.nextPageToken` will be set and the caller should provide its value as a `token` request parameter to retrieve the next page. This method should no longer be used to retrieve subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"maxResults":{"description":"Deprecated and ignored. The page size is determined by the server.","format":"int64","type":"integer"},"packageName":{"description":"Package name of the app.","type":"string"},"startIndex":{"description":"Deprecated and ignored. Set the `token` parameter to retrieve the next page.","format":"int64","type":"integer"},"token":{"description":"Pagination token. If empty, list starts at the first product.","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "token".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "startIndex".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "maxResults".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_134() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_update".to_string(),
            description: "Updates an in-app product (a managed product or a subscription). This method should no longer be used to update subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"allowMissing":{"description":"If set to true, and the in-app product with the given package_name and sku doesn't exist, the in-app product will be created.","type":"boolean"},"autoConvertMissingPrices":{"description":"If true the prices for all regions targeted by the parent app that don't have a price specified for this in-app product will be auto converted to the target currency based on the default price. Defaults to false.","type":"boolean"},"body":{"description":"An in-app product. The resource for InappproductsService.","properties":{"defaultLanguage":{"description":"Default language of the localized data, as defined by BCP-47. e.g. \"en-US\".","type":"string"},"defaultPrice":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"gracePeriod":{"description":"Grace period of the subscription, specified in ISO 8601 format. Allows developers to give their subscribers a grace period when the payment for the new recurrence period is declined. Acceptable values are P0D (zero days), P3D (three days), P7D (seven days), P14D (14 days), and P30D (30 days).","type":"string"},"listings":{"additionalProperties":{"description":"Store listing of a single in-app product.","properties":{"benefits":{"description":"Localized entitlement benefits for a subscription.","items":{"type":"string"},"type":"array"},"description":{"description":"Description for the store listing.","type":"string"},"title":{"description":"Title for the store listing.","type":"string"}},"type":"object"},"description":"List of localized title and description data. Map key is the language of the localized data, as defined by BCP-47, e.g. \"en-US\".","type":"object"},"managedProductTaxesAndComplianceSettings":{"description":"Details about taxation and legal compliance for managed products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this in-app product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the in-app product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"packageName":{"description":"Package name of the parent app.","type":"string"},"prices":{"additionalProperties":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"description":"Prices per buyer region. None of these can be zero, as in-app products are never free. Map key is region code, as defined by ISO 3166-2.","type":"object"},"purchaseType":{"description":"The type of the product, e.g. a recurring subscription.","enum":["purchaseTypeUnspecified","managedUser","subscription"],"type":"string"},"sku":{"description":"Stock-keeping-unit (SKU) of the product, unique within an app.","type":"string"},"status":{"description":"The status of the product, e.g. whether it's active.","enum":["statusUnspecified","active","inactive"],"type":"string"},"subscriptionPeriod":{"description":"Subscription period, specified in ISO 8601 format. Acceptable values are P1W (one week), P1M (one month), P3M (three months), P6M (six months), and P1Y (one year).","type":"string"},"subscriptionTaxesAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"trialPeriod":{"description":"Trial period, specified in ISO 8601 format. Acceptable values are anything between P7D (seven days) and P999D (999 days).","type":"string"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"required":["packageName","sku","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts/{sku}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "allowMissing".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "autoConvertMissingPrices".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "sku".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.update".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_135() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_batchGet".to_string(),
            description: "Reads multiple in-app products, which can be managed products or subscriptions. This method should not be used to retrieve subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app products.","items":{"type":"string"},"type":"array"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts:batchGet".to_string(),
                params: vec![
                    ParamBinding {
                        name: "sku".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.batchGet".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_136() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_patch".to_string(),
            description: "Patches an in-app product (a managed product or a subscription). This method should no longer be used to update subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"autoConvertMissingPrices":{"description":"If true the prices for all regions targeted by the parent app that don't have a price specified for this in-app product will be auto converted to the target currency based on the default price. Defaults to false.","type":"boolean"},"body":{"description":"An in-app product. The resource for InappproductsService.","properties":{"defaultLanguage":{"description":"Default language of the localized data, as defined by BCP-47. e.g. \"en-US\".","type":"string"},"defaultPrice":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"gracePeriod":{"description":"Grace period of the subscription, specified in ISO 8601 format. Allows developers to give their subscribers a grace period when the payment for the new recurrence period is declined. Acceptable values are P0D (zero days), P3D (three days), P7D (seven days), P14D (14 days), and P30D (30 days).","type":"string"},"listings":{"additionalProperties":{"description":"Store listing of a single in-app product.","properties":{"benefits":{"description":"Localized entitlement benefits for a subscription.","items":{"type":"string"},"type":"array"},"description":{"description":"Description for the store listing.","type":"string"},"title":{"description":"Title for the store listing.","type":"string"}},"type":"object"},"description":"List of localized title and description data. Map key is the language of the localized data, as defined by BCP-47, e.g. \"en-US\".","type":"object"},"managedProductTaxesAndComplianceSettings":{"description":"Details about taxation and legal compliance for managed products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this in-app product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the in-app product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"packageName":{"description":"Package name of the parent app.","type":"string"},"prices":{"additionalProperties":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"description":"Prices per buyer region. None of these can be zero, as in-app products are never free. Map key is region code, as defined by ISO 3166-2.","type":"object"},"purchaseType":{"description":"The type of the product, e.g. a recurring subscription.","enum":["purchaseTypeUnspecified","managedUser","subscription"],"type":"string"},"sku":{"description":"Stock-keeping-unit (SKU) of the product, unique within an app.","type":"string"},"status":{"description":"The status of the product, e.g. whether it's active.","enum":["statusUnspecified","active","inactive"],"type":"string"},"subscriptionPeriod":{"description":"Subscription period, specified in ISO 8601 format. Acceptable values are P1W (one week), P1M (one month), P3M (three months), P6M (six months), and P1Y (one year).","type":"string"},"subscriptionTaxesAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"trialPeriod":{"description":"Trial period, specified in ISO 8601 format. Acceptable values are anything between P7D (seven days) and P999D (999 days).","type":"string"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"required":["sku","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts/{sku}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "sku".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "latencyTolerance".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "autoConvertMissingPrices".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.patch".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_137() -> ToolSpec {
    ToolSpec {
            name: "inappproducts_batchUpdate".to_string(),
            description: "Updates or inserts one or more in-app products (managed products or subscriptions). Set the latencyTolerance field on nested requests to PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT to achieve maximum update throughput. This method should no longer be used to update subscriptions. See [this article](https://android-developers.googleblog.com/2023/06/changes-to-google-play-developer-api-june-2023.html) for more information.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request to update or insert one or more in-app products.","properties":{"requests":{"description":"Required. Individual update requests. At least one request is required. Can contain up to 100 requests. All requests must correspond to different in-app products.","items":{"description":"Request to update an in-app product.","properties":{"allowMissing":{"description":"If set to true, and the in-app product with the given package_name and sku doesn't exist, the in-app product will be created.","type":"boolean"},"autoConvertMissingPrices":{"description":"If true the prices for all regions targeted by the parent app that don't have a price specified for this in-app product will be auto converted to the target currency based on the default price. Defaults to false.","type":"boolean"},"inappproduct":{"description":"An in-app product. The resource for InappproductsService.","properties":{"defaultLanguage":{"description":"Default language of the localized data, as defined by BCP-47. e.g. \"en-US\".","type":"string"},"defaultPrice":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"gracePeriod":{"description":"Grace period of the subscription, specified in ISO 8601 format. Allows developers to give their subscribers a grace period when the payment for the new recurrence period is declined. Acceptable values are P0D (zero days), P3D (three days), P7D (seven days), P14D (14 days), and P30D (30 days).","type":"string"},"listings":{"additionalProperties":{"description":"Store listing of a single in-app product.","properties":{"benefits":{"description":"Localized entitlement benefits for a subscription.","items":{"type":"string"},"type":"array"},"description":{"description":"Description for the store listing.","type":"string"},"title":{"description":"Title for the store listing.","type":"string"}},"type":"object"},"description":"List of localized title and description data. Map key is the language of the localized data, as defined by BCP-47, e.g. \"en-US\".","type":"object"},"managedProductTaxesAndComplianceSettings":{"description":"Details about taxation and legal compliance for managed products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this in-app product is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the in-app product. Product tax category determines the transaction tax rates applied to the product. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"packageName":{"description":"Package name of the parent app.","type":"string"},"prices":{"additionalProperties":{"description":"Definition of a price, i.e. currency and units.","properties":{"currency":{"description":"3 letter Currency code, as defined by ISO 4217. See java/com/google/common/money/CurrencyCode.java","type":"string"},"priceMicros":{"description":"Price in 1/million of the currency base unit, represented as a string.","type":"string"}},"type":"object"},"description":"Prices per buyer region. None of these can be zero, as in-app products are never free. Map key is region code, as defined by ISO 3166-2.","type":"object"},"purchaseType":{"description":"The type of the product, e.g. a recurring subscription.","enum":["purchaseTypeUnspecified","managedUser","subscription"],"type":"string"},"sku":{"description":"Stock-keeping-unit (SKU) of the product, unique within an app.","type":"string"},"status":{"description":"The status of the product, e.g. whether it's active.","enum":["statusUnspecified","active","inactive"],"type":"string"},"subscriptionPeriod":{"description":"Subscription period, specified in ISO 8601 format. Acceptable values are P1W (one week), P1M (one month), P3M (three months), P6M (six months), and P1Y (one year).","type":"string"},"subscriptionTaxesAndComplianceSettings":{"description":"Details about taxation, Google Play policy, and legal compliance for subscription products.","properties":{"eeaWithdrawalRightType":{"description":"Digital content or service classification for products distributed to users in the European Economic Area (EEA). The withdrawal regime under EEA consumer laws depends on this classification. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/10463498) for more information.","enum":["WITHDRAWAL_RIGHT_TYPE_UNSPECIFIED","WITHDRAWAL_RIGHT_DIGITAL_CONTENT","WITHDRAWAL_RIGHT_SERVICE"],"type":"string"},"isTokenizedDigitalAsset":{"description":"Whether this subscription is declared as a product representing a tokenized digital asset.","type":"boolean"},"productTaxCategoryCode":{"description":"Product tax category code to assign to the subscription. Product tax category determines the transaction tax rates applied to the subscription. Refer to the [Help Center article](https://support.google.com/googleplay/android-developer/answer/16408159) for more information.","type":"string"},"regionalProductAgeRatingInfos":{"description":"Regional age rating information. Currently this field is only supported for region code `US`.","items":{"description":"Details about the age rating for a specific geographic region.","properties":{"productAgeRatingTier":{"description":"The age rating tier of a product for the given region.","enum":["PRODUCT_AGE_RATING_TIER_UNKNOWN","PRODUCT_AGE_RATING_TIER_EVERYONE","PRODUCT_AGE_RATING_TIER_THIRTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_SIXTEEN_AND_ABOVE","PRODUCT_AGE_RATING_TIER_EIGHTEEN_AND_ABOVE"],"type":"string"},"regionCode":{"description":"Region code this configuration applies to, as defined by ISO 3166-2, e.g. \"US\".","type":"string"}},"type":"object"},"type":"array"},"taxRateInfoByRegionCode":{"additionalProperties":{"description":"Specified details about taxation in a given geographical region.","properties":{"eligibleForStreamingServiceTaxRate":{"description":"You must tell us if your app contains streaming products to correctly charge US state and local sales tax. Field only supported in the United States.","type":"boolean"},"streamingTaxType":{"description":"To collect communications or amusement taxes in the United States, choose the appropriate tax category. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498#streaming_tax).","enum":["STREAMING_TAX_TYPE_UNSPECIFIED","STREAMING_TAX_TYPE_TELCO_VIDEO_RENTAL","STREAMING_TAX_TYPE_TELCO_VIDEO_SALES","STREAMING_TAX_TYPE_TELCO_VIDEO_MULTI_CHANNEL","STREAMING_TAX_TYPE_TELCO_AUDIO_RENTAL","STREAMING_TAX_TYPE_TELCO_AUDIO_SALES","STREAMING_TAX_TYPE_TELCO_AUDIO_MULTI_CHANNEL"],"type":"string"},"taxTier":{"description":"Tax tier to specify reduced tax rate. Developers who sell digital news, magazines, newspapers, books, or audiobooks in various regions may be eligible for reduced tax rates. [Learn more](https://support.google.com/googleplay/android-developer/answer/10463498).","enum":["TAX_TIER_UNSPECIFIED","TAX_TIER_BOOKS_1","TAX_TIER_NEWS_1","TAX_TIER_NEWS_2","TAX_TIER_MUSIC_OR_AUDIO_1","TAX_TIER_LIVE_OR_BROADCAST_1"],"type":"string"}},"type":"object"},"description":"A mapping from region code to tax rate details. The keys are region codes as defined by Unicode's \"CLDR\".","type":"object"}},"type":"object"},"trialPeriod":{"description":"Trial period, specified in ISO 8601 format. Acceptable values are anything between P7D (seven days) and P999D (999 days).","type":"string"}},"type":"object"},"latencyTolerance":{"description":"Optional. The latency tolerance for the propagation of this product update. Defaults to latency-sensitive.","enum":["PRODUCT_UPDATE_LATENCY_TOLERANCE_UNSPECIFIED","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_SENSITIVE","PRODUCT_UPDATE_LATENCY_TOLERANCE_LATENCY_TOLERANT"],"type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"sku":{"description":"Unique identifier for the in-app product.","type":"string"}},"type":"object"},"type":"array"}},"type":"object"},"packageName":{"description":"Package name of the app.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/inappproducts:batchUpdate".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("inappproducts.batchUpdate".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_138() -> ToolSpec {
    ToolSpec {
            name: "generatedapks_list".to_string(),
            description: "Returns download metadata for all APKs that were generated from a given app bundle.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Package name of the app.","type":"string"},"versionCode":{"description":"Version code of the app bundle.","format":"int32","type":"integer"}},"required":["packageName","versionCode"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/generatedApks/{versionCode}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("generatedapks.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_139() -> ToolSpec {
    ToolSpec {
            name: "generatedapks_download".to_string(),
            description: "Downloads a single signed APK generated from an app bundle.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"downloadId":{"description":"Download ID, which uniquely identifies the APK to download. Can be obtained from the response of `generatedapks.list` method.","type":"string"},"packageName":{"description":"Package name of the app.","type":"string"},"versionCode":{"description":"Version code of the app bundle.","format":"int32","type":"integer"}},"required":["versionCode","downloadId","packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/generatedApks/{versionCode}/downloads/{downloadId}:download".to_string(),
                params: vec![
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "downloadId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("generatedapks.download".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_140() -> ToolSpec {
    ToolSpec {
            name: "apprecovery_list".to_string(),
            description: "List all app recovery action resources associated with a particular package name and app version.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"packageName":{"description":"Required. Package name of the app for which list of recovery actions is requested.","type":"string"},"versionCode":{"description":"Required. Version code targeted by the list of recovery actions.","format":"int64","type":"string"}},"required":["packageName"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/appRecoveries".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "versionCode".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apprecovery.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_141() -> ToolSpec {
    ToolSpec {
            name: "apprecovery_addTargeting".to_string(),
            description: "Incrementally update targeting for a recovery action. Note that only the criteria selected during the creation of recovery action can be expanded.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appRecoveryId":{"description":"Required. ID corresponding to the app recovery action.","format":"int64","type":"string"},"body":{"description":"Request message for AddTargeting.","properties":{"targetingUpdate":{"description":"Update type for targeting. Note it is always a subset Targeting.","properties":{"allUsers":{"description":"Object representation to describe all set of users.","properties":{"isAllUsersRequested":{"description":"Required. Set to true if all set of users are needed.","type":"boolean"}},"type":"object"},"androidSdks":{"description":"Android api level targeting data for app recovery action targeting.","properties":{"sdkLevels":{"description":"Android api levels of devices targeted by recovery action. See https://developer.android.com/guide/topics/manifest/uses-sdk-element#ApiLevels for different api levels in android.","items":{"format":"int64","type":"string"},"type":"array"}},"type":"object"},"regions":{"description":"Region targeting data for app recovery action targeting.","properties":{"regionCode":{"description":"Regions targeted by the recovery action. Region codes are ISO 3166 Alpha-2 country codes. For example, US stands for United States of America. See https://www.iso.org/iso-3166-country-codes.html for the complete list of country codes.","items":{"type":"string"},"type":"array"}},"type":"object"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. Package name of the app for which recovery action is to be updated.","type":"string"}},"required":["packageName","appRecoveryId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/appRecoveries/{appRecoveryId}:addTargeting".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "appRecoveryId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apprecovery.addTargeting".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_142() -> ToolSpec {
    ToolSpec {
            name: "apprecovery_create".to_string(),
            description: "Create an app recovery action with recovery status as DRAFT. Note that this action does not execute the recovery action.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for CreateDraftAppRecovery.","properties":{"remoteInAppUpdate":{"description":"Object representation for Remote in-app update action type.","properties":{"isRemoteInAppUpdateRequested":{"description":"Required. Set to true if Remote In-App Update action type is needed.","type":"boolean"}},"type":"object"},"targeting":{"description":"Targeting details for a recovery action such as regions, android sdk levels, app versions etc.","properties":{"allUsers":{"description":"Object representation to describe all set of users.","properties":{"isAllUsersRequested":{"description":"Required. Set to true if all set of users are needed.","type":"boolean"}},"type":"object"},"androidSdks":{"description":"Android api level targeting data for app recovery action targeting.","properties":{"sdkLevels":{"description":"Android api levels of devices targeted by recovery action. See https://developer.android.com/guide/topics/manifest/uses-sdk-element#ApiLevels for different api levels in android.","items":{"format":"int64","type":"string"},"type":"array"}},"type":"object"},"regions":{"description":"Region targeting data for app recovery action targeting.","properties":{"regionCode":{"description":"Regions targeted by the recovery action. Region codes are ISO 3166 Alpha-2 country codes. For example, US stands for United States of America. See https://www.iso.org/iso-3166-country-codes.html for the complete list of country codes.","items":{"type":"string"},"type":"array"}},"type":"object"},"versionList":{"description":"Data format for a list of app versions.","properties":{"versionCodes":{"description":"List of app version codes.","items":{"format":"int64","type":"string"},"type":"array"}},"type":"object"},"versionRange":{"description":"Data format for a continuous range of app versions.","properties":{"versionCodeEnd":{"description":"Highest app version in the range, inclusive.","format":"int64","type":"string"},"versionCodeStart":{"description":"Lowest app version in the range, inclusive.","format":"int64","type":"string"}},"type":"object"}},"type":"object"}},"type":"object"},"packageName":{"description":"Required. Package name of the app on which recovery action is performed.","type":"string"}},"required":["packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/appRecoveries".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apprecovery.create".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_143() -> ToolSpec {
    ToolSpec {
            name: "apprecovery_cancel".to_string(),
            description: "Cancel an already executing app recovery action. Note that this action changes status of the recovery action to CANCELED.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appRecoveryId":{"description":"Required. ID corresponding to the app recovery action.","format":"int64","type":"string"},"body":{"description":"Request message for CancelAppRecovery.","properties":{},"type":"object"},"packageName":{"description":"Required. Package name of the app for which recovery action cancellation is requested.","type":"string"}},"required":["appRecoveryId","packageName","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/appRecoveries/{appRecoveryId}:cancel".to_string(),
                params: vec![
                    ParamBinding {
                        name: "appRecoveryId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apprecovery.cancel".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_144() -> ToolSpec {
    ToolSpec {
            name: "apprecovery_deploy".to_string(),
            description: "Deploy an already created app recovery action with recovery status DRAFT. Note that this action activates the recovery action for all targeted users and changes its status to ACTIVE.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"appRecoveryId":{"description":"Required. ID corresponding to the app recovery action to deploy.","format":"int64","type":"string"},"body":{"description":"Request message for DeployAppRecovery.","properties":{},"type":"object"},"packageName":{"description":"Required. Package name of the app for which recovery action is deployed.","type":"string"}},"required":["packageName","appRecoveryId","body"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{packageName}/appRecoveries/{appRecoveryId}:deploy".to_string(),
                params: vec![
                    ParamBinding {
                        name: "packageName".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "appRecoveryId".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apprecovery.deploy".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_145() -> ToolSpec {
    ToolSpec {
            name: "anomalies_list".to_string(),
            description: "Lists anomalies in any of the datasets.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"filter":{"description":"Optional. Filtering criteria for anomalies. For basic filter guidance, please check: https://google.aip.dev/160. **Supported functions:** * `activeBetween(startTime, endTime)`: If specified, only list anomalies that were active in between `startTime` (inclusive) and `endTime` (exclusive). Both parameters are expected to conform to an RFC-3339 formatted string (e.g. `2012-04-21T11:30:00-04:00`). UTC offsets are supported. Both `startTime` and `endTime` accept the special value `UNBOUNDED`, to signify intervals with no lower or upper bound, respectively. Examples: * `activeBetween(\"2021-04-21T11:30:00Z\", \"2021-07-21T00:00:00Z\")` * `activeBetween(UNBOUNDED, \"2021-11-21T00:00:00-04:00\")` * `activeBetween(\"2021-07-21T00:00:00-04:00\", UNBOUNDED)`","type":"string"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 10 anomalies will be returned. The maximum value is 100; values above 100 will be coerced to 100.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `ListErrorReports` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `ListErrorReports` must match the call that provided the page token.","type":"string"},"parent":{"description":"Required. Parent app for which anomalies were detected. Format: apps/{app}","type":"string"}},"required":["parent"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+parent}/anomalies".to_string(),
                params: vec![
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "filter".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("anomalies.list".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_146() -> ToolSpec {
    ToolSpec {
            name: "apps_fetchReleaseFilterOptions".to_string(),
            description: "Describes filtering options for releases.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. Name of the resource, i.e. app the filtering options are for. Format: apps/{app}","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:fetchReleaseFilterOptions".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apps.fetchReleaseFilterOptions".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_147() -> ToolSpec {
    ToolSpec {
            name: "apps_search".to_string(),
            description: "Searches for Apps accessible by the user.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"pageSize":{"description":"Optional. The maximum number of apps to return. The service may return fewer than this value. If unspecified, at most 50 apps will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `SearchAccessibleApps` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `SearchAccessibleApps` must match the call that provided the page token.","type":"string"}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/apps:search".to_string(),
                params: vec![
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("apps.search".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_148() -> ToolSpec {
    ToolSpec {
            name: "vitals_stuckbackgroundwakelockrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/stuckBackgroundWakelockRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.stuckbackgroundwakelockrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_149() -> ToolSpec {
    ToolSpec {
            name: "vitals_stuckbackgroundwakelockrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryStuckBackgroundWakelockRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `stuckBgWakelockRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that had a wakelock held in the background for longer than 1 hour. * `stuckBgWakelockRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `stuckBgWakelockRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `stuckBgWakelockRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `stuckBgWakelockRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `stuckBgWakelockRate` metric. A user is counted in this metric if they app was doing any work on the device, i.e., not just active foreground usage but also background work. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/stuckBackgroundWakelockRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.stuckbackgroundwakelockrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_150() -> ToolSpec {
    ToolSpec {
            name: "vitals_excessivewakeuprate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/excessiveWakeupRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.excessivewakeuprate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_151() -> ToolSpec {
    ToolSpec {
            name: "vitals_excessivewakeuprate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryExcessiveWakeupRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `excessiveWakeupRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that had more than 10 wakeups per hour. * `excessiveWakeupRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `excessiveWakeupRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `excessiveWakeupRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `excessiveWakeupRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `excessiveWakeupRate` metric. A user is counted in this metric if they app was doing any work on the device, i.e., not just active foreground usage but also background work. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/excessiveWakeupRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.excessivewakeuprate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_152() -> ToolSpec {
    ToolSpec {
            name: "vitals_crashrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryCrashRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the metrics by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `crashRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that experienced at least one crash. * `crashRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `crashRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `crashRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `crashRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `userPerceivedCrashRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that experienced at least one crash while they were actively using your app (a user-perceived crash). An app is considered to be in active use if it is displaying any activity or executing any foreground service. * `userPerceivedCrashRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedCrashRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `userPerceivedCrashRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedCrashRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `crashRate` and `userPerceivedCrashRate` metrics. A user is counted in this metric if they used the app actively during the aggregation period. An app is considered to be in active use if it is displaying any activity or executing any foreground service. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100,000; values above 100,000 will be coerced to 100,000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. **Supported values:** * `OS_PUBLIC` To select data from all publicly released Android versions. This is the default. Supports all the above dimensions. * `APP_TESTERS` To select data from users who have opted in to be testers. Supports all the above dimensions. * `OS_BETA` To select data from beta android versions only, excluding data from released android versions. Only the following dimensions are supported: * `versionCode` (int64): version of the app that was running on the user's device. * `osBuild` (string): OS build of the user's device, e.g., \"T1B2.220916.004\".","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/crashRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.crashrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_153() -> ToolSpec {
    ToolSpec {
            name: "vitals_crashrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/crashRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.crashrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_154() -> ToolSpec {
    ToolSpec {
            name: "vitals_errors_counts_query".to_string(),
            description: "Queries the metrics in the metrics set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryErrorCountMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceModel` (string): unique identifier of the user's device model. * `deviceType` (string): identifier of the device's form factor, e.g., PHONE. * `reportType` (string): the type of error. The value should correspond to one of the possible values in ErrorType. * `issueId` (string): the id an error was assigned to. The value should correspond to the `{issue}` component of the issue name. * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions and: * `isUserPerceived` (string): denotes whether error is user perceived or not, USER_PERCEIVED or NOT_USER_PERCEIVED.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `errorReportCount` (`google.type.Decimal`): Absolute count of individual error reports that have been received for an app. * `distinctUsers` (`google.type.Decimal`): Count of distinct users for which reports have been received. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. This value is not rounded, however it may be an approximation.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/errorCountMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.errors.counts.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_155() -> ToolSpec {
    ToolSpec {
            name: "vitals_errors_counts_get".to_string(),
            description: "Describes the properties of the metrics set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. Name of the errors metric set. Format: apps/{app}/errorCountMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.errors.counts.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_156() -> ToolSpec {
    ToolSpec {
            name: "vitals_errors_reports_search".to_string(),
            description: "Searches all error reports received for an app.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"filter":{"description":"Optional. A selection predicate to retrieve only a subset of the reports. For filtering basics, please check [AIP-160](https://google.aip.dev/160). ** Supported field names:** * `apiLevel`: Matches error reports that occurred in the requested Android versions (specified as the numeric API level) only. Example: `apiLevel = 28 OR apiLevel = 29`. * `versionCode`: Matches error reports that occurred in the requested app version codes only. Example: `versionCode = 123 OR versionCode = 456`. * `deviceModel`: Matches error issues that occurred in the requested devices. Example: `deviceModel = \"google/walleye\" OR deviceModel = \"google/marlin\"`. * `deviceBrand`: Matches error issues that occurred in the requested device brands. Example: `deviceBrand = \"Google\". * `deviceType`: Matches error reports that occurred in the requested device types. Example: `deviceType = \"PHONE\"`. * `errorIssueType`: Matches error reports of the requested types only. Valid candidates: `CRASH`, `ANR`, `NON_FATAL`. Example: `errorIssueType = CRASH OR errorIssueType = ANR`. * `errorIssueId`: Matches error reports belonging to the requested error issue ids only. Example: `errorIssueId = 1234 OR errorIssueId = 4567`. * `errorReportId`: Matches error reports with the requested error report id. Example: `errorReportId = 1234 OR errorReportId = 4567`. * `appProcessState`: Matches error reports on the process state of an app, indicating whether an app runs in the foreground (user-visible) or background. Valid candidates: `FOREGROUND`, `BACKGROUND`. Example: `appProcessState = FOREGROUND`. * `isUserPerceived`: Matches error reports that are user-perceived. It is not accompanied by any operators. Example: `isUserPerceived`. ** Supported operators:** * Comparison operators: The only supported comparison operator is equality. The filtered field must appear on the left hand side of the comparison. * Logical Operators: Logical operators `AND` and `OR` can be used to build complex filters following a conjunctive normal form (CNF), i.e., conjunctions of disjunctions. The `OR` operator takes precedence over `AND` so the use of parenthesis is not necessary when building CNF. The `OR` operator is only supported to build disjunctions that apply to the same field, e.g., `versionCode = 123 OR versionCode = ANR`. The filter expression `versionCode = 123 OR errorIssueType = ANR` is not valid. ** Examples ** Some valid filtering expressions: * `versionCode = 123 AND errorIssueType = ANR` * `versionCode = 123 AND errorIssueType = OR errorIssueType = CRASH` * `versionCode = 123 AND (errorIssueType = OR errorIssueType = CRASH)`","type":"string"},"interval.endTime.day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"interval.endTime.hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"interval.endTime.minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"interval.endTime.month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"interval.endTime.nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"interval.endTime.seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"interval.endTime.timeZone.id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"interval.endTime.timeZone.version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"},"interval.endTime.utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"interval.endTime.year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"},"interval.startTime.day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"interval.startTime.hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"interval.startTime.minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"interval.startTime.month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"interval.startTime.nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"interval.startTime.seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"interval.startTime.timeZone.id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"interval.startTime.timeZone.version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"},"interval.startTime.utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"interval.startTime.year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"},"pageSize":{"description":"Optional. The maximum number of reports to return. The service may return fewer than this value. If unspecified, at most 50 reports will be returned. The maximum value is 100; values above 100 will be coerced to 100.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous `SearchErrorReports` call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to `SearchErrorReports` must match the call that provided the page token.","type":"string"},"parent":{"description":"Required. Parent resource of the reports, indicating the application for which they were received. Format: apps/{app}","type":"string"}},"required":["parent"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+parent}/errorReports:search".to_string(),
                params: vec![
                    ParamBinding {
                        name: "interval.startTime.timeZone.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "filter".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.hours".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.year".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.month".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.nanos".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.nanos".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.day".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.minutes".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.utcOffset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.minutes".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.year".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.day".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.seconds".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "interval.startTime.hours".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.timeZone.id".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.seconds".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.timeZone.id".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.month".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.timeZone.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.utcOffset".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.errors.reports.search".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_157() -> ToolSpec {
    ToolSpec {
            name: "vitals_errors_issues_search".to_string(),
            description: "Searches all error issues in which reports have been grouped.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"filter":{"description":"Optional. A selection predicate to retrieve only a subset of the issues. Counts in the returned error issues will only reflect occurrences that matched the filter. For filtering basics, please check [AIP-160](https://google.aip.dev/160). ** Supported field names:** * `apiLevel`: Matches error issues that occurred in the requested Android versions (specified as the numeric API level) only. Example: `apiLevel = 28 OR apiLevel = 29`. * `versionCode`: Matches error issues that occurred in the requested app version codes only. Example: `versionCode = 123 OR versionCode = 456`. * `deviceModel`: Matches error issues that occurred in the requested devices. Example: `deviceModel = \"google/walleye\" OR deviceModel = \"google/marlin\"`. * `deviceBrand`: Matches error issues that occurred in the requested device brands. Example: `deviceBrand = \"Google\". * `deviceType`: Matches error issues that occurred in the requested device types. Example: `deviceType = \"PHONE\"`. * `errorIssueType`: Matches error issues of the requested types only. Valid candidates: `CRASH`, `ANR`, `NON_FATAL`. Example: `errorIssueType = CRASH OR errorIssueType = ANR`. * `appProcessState`: Matches error issues on the process state of an app, indicating whether an app runs in the foreground (user-visible) or background. Valid candidates: `FOREGROUND`, `BACKGROUND`. Example: `appProcessState = FOREGROUND`. * `isUserPerceived`: Matches error issues that are user-perceived. It is not accompanied by any operators. Example: `isUserPerceived`. ** Supported operators:** * Comparison operators: The only supported comparison operator is equality. The filtered field must appear on the left hand side of the comparison. * Logical Operators: Logical operators `AND` and `OR` can be used to build complex filters following a conjunctive normal form (CNF), i.e., conjunctions of disjunctions. The `OR` operator takes precedence over `AND` so the use of parenthesis is not necessary when building CNF. The `OR` operator is only supported to build disjunctions that apply to the same field, e.g., `versionCode = 123 OR errorIssueType = ANR` is not a valid filter. ** Examples ** Some valid filtering expressions: * `versionCode = 123 AND errorIssueType = ANR` * `versionCode = 123 AND errorIssueType = OR errorIssueType = CRASH` * `versionCode = 123 AND (errorIssueType = OR errorIssueType = CRASH)`","type":"string"},"interval.endTime.day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"interval.endTime.hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"interval.endTime.minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"interval.endTime.month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"interval.endTime.nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"interval.endTime.seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"interval.endTime.timeZone.id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"interval.endTime.timeZone.version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"},"interval.endTime.utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"interval.endTime.year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"},"interval.startTime.day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"interval.startTime.hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"interval.startTime.minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"interval.startTime.month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"interval.startTime.nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"interval.startTime.seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"interval.startTime.timeZone.id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"interval.startTime.timeZone.version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"},"interval.startTime.utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"interval.startTime.year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"},"orderBy":{"description":"Optional. Specifies a field that will be used to order the results. ** Supported dimensions:** * `errorReportCount`: Orders issues by number of error reports. * `distinctUsers`: Orders issues by number of unique affected users. ** Supported operations:** * `asc` for ascending order. * `desc` for descending order. Format: A field and an operation, e.g., `errorReportCount desc` *Note:* currently only one field is supported at a time.","type":"string"},"pageSize":{"description":"Optional. The maximum number of error issues to return. The service may return fewer than this value. If unspecified, at most 50 error issues will be returned. The maximum value is 1000; values above 1000 will be coerced to 1000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"parent":{"description":"Required. Parent resource of the error issues, indicating the application for which they were received. Format: apps/{app}","type":"string"},"sampleErrorReportLimit":{"description":"Optional. Number of sample error reports to return per ErrorIssue. If unspecified, 0 will be used. *Note:* currently only 0 and 1 are supported.","format":"int32","type":"integer"}},"required":["parent"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+parent}/errorIssues:search".to_string(),
                params: vec![
                    ParamBinding {
                        name: "interval.endTime.year".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.seconds".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.month".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.timeZone.id".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "parent".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "interval.startTime.minutes".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.day".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.timeZone.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageToken".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.hours".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.day".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.seconds".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.year".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.hours".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.utcOffset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.utcOffset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "pageSize".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "sampleErrorReportLimit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.timeZone.version".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "orderBy".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.nanos".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.timeZone.id".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.month".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.startTime.nanos".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "filter".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "interval.endTime.minutes".to_string(),
                        location: ParamLocation::Query,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.errors.issues.search".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_158() -> ToolSpec {
    ToolSpec {
            name: "vitals_slowrenderingrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/slowRenderingRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.slowrenderingrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_159() -> ToolSpec {
    ToolSpec {
            name: "vitals_slowrenderingrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QuerySlowRenderingRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (3GB, 4GB, etc.). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `slowRenderingRate20Fps` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that had a slow rendering. * `slowRenderingRate20Fps7dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowRenderingRate20Fps` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `slowRenderingRate20Fps28dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowRenderingRate20Fps` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `slowRenderingRate30Fps` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that had a slow rendering. * `slowRenderingRate30Fps7dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowRenderingRate30Fps` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `slowRenderingRate30Fps28dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowRenderingRate30Fps` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `slowRenderingRate20Fps`/`slowRenderingRate30Fps` metric. A user is counted in this metric if their app was launched in the device. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/slowRenderingRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.slowrenderingrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_160() -> ToolSpec {
    ToolSpec {
            name: "vitals_anrrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryAnrRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the metrics by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `anrRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that experienced at least one ANR. * `anrRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `anrRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `anrRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `anrRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `userPerceivedAnrRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that experienced at least one user-perceived ANR. User-perceived ANRs are currently those of 'Input dispatching' type. * `userPerceivedAnrRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedAnrRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. Not supported in HOURLY granularity. * `userPerceivedAnrRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedAnrRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. Not . supported in HOURLY granularity. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `anrRate` and `userPerceivedAnrRate` metrics. A user is counted in this metric if they used the app in the foreground during the aggregation period. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100,000; values above 100,000 will be coerced to 100,000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. **Supported values:** * `OS_PUBLIC` To select data from all publicly released Android versions. This is the default. Supports all the above dimensions. * `APP_TESTERS` To select data from users who have opted in to be testers. Supports all the above dimensions. * `OS_BETA` To select data from beta android versions only, excluding data from released android versions. Only the following dimensions are supported: * `versionCode` (int64): version of the app that was running on the user's device. * `osBuild` (string): OS build of the user's device, e.g., \"T1B2.220916.004\".","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/anrRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.anrrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_161() -> ToolSpec {
    ToolSpec {
            name: "vitals_anrrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/anrRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.anrrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_162() -> ToolSpec {
    ToolSpec {
            name: "vitals_lmkrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/lmkRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.lmkrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_163() -> ToolSpec {
    ToolSpec {
            name: "vitals_lmkrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryLmkRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the metrics by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `userPerceivedLmkRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that experienced at least one LMK while they were actively using your app (a user-perceived LMK). An app is considered to be in active use if it is displaying any activity or executing any foreground service. * `userPerceivedLmkRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedLmkRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `userPerceivedLmkRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `userPerceivedLmkRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `userPerceivedLmkRate` metrics. A user is counted in this metric if they used the app in the foreground during the aggregation period. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100,000; values above 100,000 will be coerced to 100,000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. **Supported values:** * `OS_PUBLIC` To select data from all publicly released Android versions. This is the default. Supports all the above dimensions. * `APP_TESTERS` To select data from users who have opted in to be testers. Supports all the above dimensions. * `OS_BETA` To select data from beta android versions only, excluding data from released android versions. Only the following dimensions are supported: * `versionCode` (int64): version of the app that was running on the user's device. * `osBuild` (string): OS build of the user's device, e.g., \"T1B2.220916.004\".","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/lmkRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.lmkrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_164() -> ToolSpec {
    ToolSpec {
            name: "vitals_anonrssandswapmemoryusage_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. * The resource name. Format: apps/{app}/anonRssAndSwapMemoryUsageMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.anonrssandswapmemoryusage.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_165() -> ToolSpec {
    ToolSpec {
            name: "vitals_anonrssandswapmemoryusage_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryAnonRssAndSwapMemoryUsageMetricSet.","properties":{"dimensions":{"description":"Optional. * Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (3GB, 4GB, etc.). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi. * `processName` (string): the name of the process that was running, e.g., com.example.app. * `appState` (string): the state of the app when memory was collected, e.g., FOREGROUND.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. * Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. * Metrics to aggregate. **Supported metrics:** * `anonRssAndSwapMemoryUsageP50` (`google.type.Decimal`): 50th percentile of anon RSS and swap memory usage. * `anonRssAndSwapMemoryUsageP75` (`google.type.Decimal`): 75th percentile of anon RSS and swap memory usage. * `anonRssAndSwapMemoryUsageP90` (`google.type.Decimal`): 90th percentile of anon RSS and swap memory usage. * `anonRssAndSwapMemoryUsageP95` (`google.type.Decimal`): 95th percentile of anon RSS and swap memory usage. * `anonRssAndSwapMemoryUsageP99` (`google.type.Decimal`): 99th percentile of anon RSS and swap memory usage. * `distinctUsers` (`google.type.Decimal`): Count of distinct users for which memory metrics were reported during the aggregation period. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. * Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. * A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. * User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. * The resource name. Format: apps/{app}/anonRssAndSwapMemoryUsageMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.anonrssandswapmemoryusage.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_166() -> ToolSpec {
    ToolSpec {
            name: "vitals_slowstartrate_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/slowStartRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.slowstartrate.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_167() -> ToolSpec {
    ToolSpec {
            name: "vitals_slowstartrate_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QuerySlowStartRateMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (e.g., 1024 for 1-1.5GB, 4096 for 4-6GB). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. [Reference](https://developer.android.com/reference/android/os/Build#SOC_MANUFACTURER) * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". [Reference](https://developer.android.com/reference/android/os/Build#SOC_MODEL) * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `slowStartRate` (`google.type.Decimal`): Percentage of distinct users in the aggregation period that had a slow start. * `slowStartRate7dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowStartRate` in the last 7 days. The daily values are weighted by the count of distinct users for the day. * `slowStartRate28dUserWeighted` (`google.type.Decimal`): Rolling average value of `slowStartRate` in the last 28 days. The daily values are weighted by the count of distinct users for the day. * `distinctUsers` (`google.type.Decimal`): Count of distinct users in the aggregation period that were used as normalization value for the `slowStartRate` metric. A user is counted in this metric if their app was launched in the device. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/slowStartRateMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.slowstartrate.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_168() -> ToolSpec {
    ToolSpec {
            name: "vitals_bitmapmemoryusage_get".to_string(),
            description: "Describes the properties of the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"description":"Required. The resource name. Format: apps/{app}/bitmapMemoryUsageMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.bitmapmemoryusage.get".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_169() -> ToolSpec {
    ToolSpec {
            name: "vitals_bitmapmemoryusage_query".to_string(),
            description: "Queries the metrics in the metric set.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"body":{"description":"Request message for QueryBitmapMemoryUsageMetricSet.","properties":{"dimensions":{"description":"Optional. Dimensions to slice the data by. **Supported dimensions:** * `apiLevel` (string): the API level of Android that was running on the user's device, e.g., 26. * `versionCode` (int64): version of the app that was running on the user's device. * `deviceModel` (string): unique identifier of the user's device model. The form of the identifier is 'deviceBrand/device', where deviceBrand corresponds to Build.BRAND and device corresponds to Build.DEVICE, e.g., google/coral. * `deviceBrand` (string): unique identifier of the user's device brand, e.g., google. * `deviceType` (string): the type (also known as form factor) of the user's device, e.g., PHONE. * `countryCode` (string): the country or region of the user's device based on their IP address, represented as a 2-letter ISO-3166 code (e.g. US for the United States). * `deviceRamBucket` (int64): RAM of the device, in MB, in buckets (3GB, 4GB, etc.). * `deviceSocMake` (string): Make of the device's primary system-on-chip, e.g., Samsung. * `deviceSocModel` (string): Model of the device's primary system-on-chip, e.g., \"Exynos 2100\". * `deviceCpuMake` (string): Make of the device's CPU, e.g., Qualcomm. * `deviceCpuModel` (string): Model of the device's CPU, e.g., \"Kryo 240\". * `deviceGpuMake` (string): Make of the device's GPU, e.g., ARM. * `deviceGpuModel` (string): Model of the device's GPU, e.g., Mali. * `deviceGpuVersion` (string): Version of the device's GPU, e.g., T750. * `deviceVulkanVersion` (string): Vulkan version of the device, e.g., \"4198400\". * `deviceGlEsVersion` (string): OpenGL ES version of the device, e.g., \"196610\". * `deviceScreenSize` (string): Screen size of the device, e.g., NORMAL, LARGE. * `deviceScreenDpi` (string): Screen density of the device, e.g., mdpi, hdpi. * `processName` (string): the name of the process that was running, e.g., com.example.app. * `appState` (string): the state of the app when memory was collected, e.g., FOREGROUND.","items":{"type":"string"},"type":"array"},"filter":{"description":"Optional. Filters to apply to data. The filtering expression follows [AIP-160](https://google.aip.dev/160) standard and supports filtering by equality of all breakdown dimensions.","type":"string"},"metrics":{"description":"Optional. Metrics to aggregate. **Supported metrics:** * `bitmapMemoryUsageP50` (`google.type.Decimal`): 50th percentile of bitmap memory usage. * `bitmapMemoryUsageP75` (`google.type.Decimal`): 75th percentile of bitmap memory usage. * `bitmapMemoryUsageP90` (`google.type.Decimal`): 90th percentile of bitmap memory usage. * `bitmapMemoryUsageP95` (`google.type.Decimal`): 95th percentile of bitmap memory usage. * `bitmapMemoryUsageP99` (`google.type.Decimal`): 99th percentile of bitmap memory usage. * `distinctUsers` (`google.type.Decimal`): Count of distinct users for which memory metrics were reported during the aggregation period. Care must be taken not to aggregate this count further, as it may result in users being counted multiple times. The value is rounded to the nearest multiple of 10, 100, 1,000 or 1,000,000, depending on the magnitude of the value.","items":{"type":"string"},"type":"array"},"pageSize":{"description":"Optional. Maximum size of the returned data. If unspecified, at most 1000 rows will be returned. The maximum value is 100000; values above 100000 will be coerced to 100000.","format":"int32","type":"integer"},"pageToken":{"description":"Optional. A page token, received from a previous call. Provide this to retrieve the subsequent page. When paginating, all other parameters provided to the request must match the call that provided the page token.","type":"string"},"timelineSpec":{"description":"Specification of the time-related aggregation parameters of a timeline. Timelines have an aggregation period (`DAILY`, `HOURLY`, etc) which defines how events are aggregated in metrics. The points in a timeline are defined by the starting DateTime of the aggregation period. The duration is implicit in the AggregationPeriod. Hourly aggregation periods, when supported by a metric set, are always specified in UTC to avoid ambiguities around daylight saving time transitions, where an hour is skipped when adopting DST, and repeated when abandoning DST. For example, the timestamp '2021-11-07 01:00:00 America/Los_Angeles' is ambiguous since it can correspond to '2021-11-07 08:00:00 UTC' or '2021-11-07 09:00:00 UTC'. Daily aggregation periods require specifying a timezone which will determine the precise instants of the start and the end of the day. Not all metric sets support all timezones, so make sure to check which timezones are supported by the metric set you want to query.","properties":{"aggregationPeriod":{"description":"Optional. Type of the aggregation period of the datapoints in the timeline. Intervals are identified by the date and time at the start of the interval.","enum":["AGGREGATION_PERIOD_UNSPECIFIED","HOURLY","DAILY","FULL_RANGE"],"type":"string"},"endTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"},"startTime":{"description":"Represents civil time (or occasionally physical time). This type can represent a civil time in one of a few possible ways: * When utc_offset is set and time_zone is unset: a civil time on a calendar day with a particular offset from UTC. * When time_zone is set and utc_offset is unset: a civil time on a calendar day in a particular time zone. * When neither time_zone nor utc_offset is set: a civil time on a calendar day in local time. The date is relative to the Proleptic Gregorian Calendar. If year, month, or day are 0, the DateTime is considered not to have a specific year, month, or day respectively. This type may also be used to represent a physical time if all the date and time fields are set and either case of the `time_offset` oneof is set. Consider using `Timestamp` message for physical time instead. If your use case also would like to store the user's timezone, that can be done in another field. This type is more flexible than some applications may want. Make sure to document and validate your application's limitations.","properties":{"day":{"description":"Optional. Day of month. Must be from 1 to 31 and valid for the year and month, or 0 if specifying a datetime without a day.","format":"int32","type":"integer"},"hours":{"description":"Optional. Hours of day in 24 hour format. Should be from 0 to 23, defaults to 0 (midnight). An API may choose to allow the value \"24:00:00\" for scenarios like business closing time.","format":"int32","type":"integer"},"minutes":{"description":"Optional. Minutes of hour of day. Must be from 0 to 59, defaults to 0.","format":"int32","type":"integer"},"month":{"description":"Optional. Month of year. Must be from 1 to 12, or 0 if specifying a datetime without a month.","format":"int32","type":"integer"},"nanos":{"description":"Optional. Fractions of seconds in nanoseconds. Must be from 0 to 999,999,999, defaults to 0.","format":"int32","type":"integer"},"seconds":{"description":"Optional. Seconds of minutes of the time. Must normally be from 0 to 59, defaults to 0. An API may allow the value 60 if it allows leap-seconds.","format":"int32","type":"integer"},"timeZone":{"description":"Represents a time zone from the [IANA Time Zone Database](https://www.iana.org/time-zones).","properties":{"id":{"description":"IANA Time Zone Database time zone. For example \"America/New_York\".","type":"string"},"version":{"description":"Optional. IANA Time Zone Database version number. For example \"2019a\".","type":"string"}},"type":"object"},"utcOffset":{"description":"UTC offset. Must be whole seconds, between -18 hours and +18 hours. For example, a UTC offset of -4:00 would be represented as { seconds: -14400 }.","type":"string"},"year":{"description":"Optional. Year of date. Must be from 1 to 9999, or 0 if specifying a datetime without a year.","format":"int32","type":"integer"}},"type":"object"}},"type":"object"},"userCohort":{"description":"Optional. User view to select. The output data will correspond to the selected view. The only supported value is `OS_PUBLIC`.","enum":["USER_COHORT_UNSPECIFIED","OS_PUBLIC","OS_BETA","APP_TESTERS"],"type":"string"}},"type":"object"},"name":{"description":"Required. The resource name. Format: apps/{app}/bitmapMemoryUsageMetricSet","type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "https://playdeveloperreporting.googleapis.com/v1beta1/{+name}:query".to_string(),
                params: vec![
                    ParamBinding {
                        name: "name".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "body".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: true,
            media: None,
        }),
            hints: ToolHints {
                title: Some("vitals.bitmapmemoryusage.query".to_string()),
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
