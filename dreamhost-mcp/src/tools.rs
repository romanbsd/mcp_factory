use mcp_factory_core::ExecutionKind;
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
            name: "listDnsRecords",
            build: build_operation_0,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createDnsRecords",
            build: build_operation_1,
        },
        mcp_factory_core::OperationDescriptor {
            name: "updateDnsRecord",
            build: build_operation_2,
        },
        mcp_factory_core::OperationDescriptor {
            name: "deleteDnsRecord",
            build: build_operation_3,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getCurrentApiIdentity",
            build: build_operation_4,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getTask",
            build: build_operation_5,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getServer",
            build: build_operation_6,
        },
        mcp_factory_core::OperationDescriptor {
            name: "updateServer",
            build: build_operation_7,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listServerPhpVersions",
            build: build_operation_8,
        },
        mcp_factory_core::OperationDescriptor {
            name: "restartServer",
            build: build_operation_9,
        },
        mcp_factory_core::OperationDescriptor {
            name: "powerCycleServer",
            build: build_operation_10,
        },
        mcp_factory_core::OperationDescriptor {
            name: "reloadServerHttpService",
            build: build_operation_11,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listServerUsers",
            build: build_operation_12,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createServerUser",
            build: build_operation_13,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getServerUser",
            build: build_operation_14,
        },
        mcp_factory_core::OperationDescriptor {
            name: "updateServerUser",
            build: build_operation_15,
        },
        mcp_factory_core::OperationDescriptor {
            name: "deleteServerUser",
            build: build_operation_16,
        },
        mcp_factory_core::OperationDescriptor {
            name: "changeServerUserPassword",
            build: build_operation_17,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listServers",
            build: build_operation_18,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getServerMetrics",
            build: build_operation_19,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsitePerformanceOverview",
            build: build_operation_20,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listWebsitePerformanceReports",
            build: build_operation_21,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsitePerformanceReport",
            build: build_operation_22,
        },
        mcp_factory_core::OperationDescriptor {
            name: "startWebsitePerformanceScan",
            build: build_operation_23,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsitePerformanceScanAvailability",
            build: build_operation_24,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsitePerformanceScanStatus",
            build: build_operation_25,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteVisitorTraffic",
            build: build_operation_26,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteBotMetrics",
            build: build_operation_27,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteBrowserMetrics",
            build: build_operation_28,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteDeviceMetrics",
            build: build_operation_29,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteLocationMetrics",
            build: build_operation_30,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsitePageMetrics",
            build: build_operation_31,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteIpStatistics",
            build: build_operation_32,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteAccessLogs",
            build: build_operation_33,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsiteErrorLogs",
            build: build_operation_34,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createOrConvertParkedWebsite",
            build: build_operation_35,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createOrConvertDnsOnlyWebsite",
            build: build_operation_36,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createOrConvertRedirectWebsite",
            build: build_operation_37,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createOrConvertMirrorWebsite",
            build: build_operation_38,
        },
        mcp_factory_core::OperationDescriptor {
            name: "createOrConvertHostedWebsite",
            build: build_operation_39,
        },
        mcp_factory_core::OperationDescriptor {
            name: "switchWebsiteServerUser",
            build: build_operation_40,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listWebsites",
            build: build_operation_41,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getWebsite",
            build: build_operation_42,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listServiceInstances",
            build: build_operation_43,
        },
        mcp_factory_core::OperationDescriptor {
            name: "getServiceInstance",
            build: build_operation_44,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listAnnouncementLists",
            build: build_operation_45,
        },
        mcp_factory_core::OperationDescriptor {
            name: "listAnnouncementListSubscribers",
            build: build_operation_46,
        },
        mcp_factory_core::OperationDescriptor {
            name: "inviteAnnouncementListSubscriber",
            build: build_operation_47,
        },
        mcp_factory_core::OperationDescriptor {
            name: "removeAnnouncementListSubscriber",
            build: build_operation_48,
        },
        mcp_factory_core::OperationDescriptor {
            name: "postAnnouncement",
            build: build_operation_49,
        },
    ]
}
fn build_operation_0() -> ToolSpec {
    ToolSpec {
            name: "listDnsRecords".to_string(),
            description: "List DNS records\n\nReturns DNS records for a domain. Multiple name or type filters are combined with OR within each filter group and AND between filter groups.\n\n**Required permission:** `dns:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"name":{"items":{"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"type":{"items":{"enum":["A","AAAA","CNAME","MX","NAPTR","PTR","SRV","TXT","NS","ALIAS","CAA"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/dns/{domain}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "name".to_string(),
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
                title: Some("List DNS records".to_string()),
                output_schema: Some(
                    serde_json::from_str(r##"{"properties":{"data":{"items":{"discriminator":{"mapping":{"A":"#/components/schemas/ARecord","AAAA":"#/components/schemas/AaaaRecord","ALIAS":"#/components/schemas/AliasRecord","CAA":"#/components/schemas/CaaRecord","CNAME":"#/components/schemas/CnameRecord","MX":"#/components/schemas/MxRecord","NAPTR":"#/components/schemas/NaptrRecord","NS":"#/components/schemas/NsRecord","PTR":"#/components/schemas/PtrRecord","SRV":"#/components/schemas/SrvRecord","TXT":"#/components/schemas/TxtRecord"},"propertyName":"type"},"oneOf":[{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"ip":{"description":"IPv4 address. CIDR notation is not supported.","example":"192.0.2.10","format":"ipv4","type":"string"}},"required":["ip"],"type":"object"},"type":{"const":"A","type":"string"},"value":{"example":"192.0.2.10","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"ip":{"description":"IPv6 address. CIDR notation is not supported.","example":"2001:db8::1","format":"ipv6","type":"string"}},"required":["ip"],"type":"object"},"type":{"const":"AAAA","type":"string"},"value":{"example":"2001:db8::1","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"Canonical target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"type":{"const":"CNAME","type":"string"},"value":{"example":"target.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"Mail exchanger hostname.","example":"mail.example.com","type":"string"},"priority":{"description":"Mail exchanger priority.","example":10,"type":"integer"}},"required":["priority","content"],"type":"object"},"type":{"const":"MX","type":"string"},"value":{"example":"10 mail.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"NAPTR replacement value. The replacement may be .","example":"sip.example.com","minLength":1,"type":"string"},"flag":{"description":"NAPTR flags. Must contain one or more lowercase characters from: a, p, s, u. Stored records created before label validation may hold other values.","example":"s","type":"string"},"order":{"description":"NAPTR order value.","example":100,"maximum":65535,"minimum":0,"type":"integer"},"preference":{"description":"NAPTR preference value.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"regex":{"description":"NAPTR regular expression.","example":"","type":"string"},"service":{"description":"NAPTR service.","example":"SIP+D2U","minLength":1,"type":"string"}},"required":["order","preference","flag","service","regex","content"],"type":"object"},"type":{"const":"NAPTR","type":"string"},"value":{"example":"10 20 \"s\" \"SIP+D2U\" \"\" sip.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"PTR target.","example":"host.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"type":{"const":"PTR","type":"string"},"value":{"example":"host.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"SRV target hostname. Use . to indicate that the service is unavailable.","example":"target.example.com","minLength":1,"type":"string"},"port":{"description":"SRV service port.","example":5060,"maximum":65535,"minimum":0,"type":"integer"},"priority":{"description":"SRV priority.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"protocol":{"description":"Protocol label without the leading underscore. Stored records created before label validation may hold other values.","example":"tcp","type":"string"},"sub":{"description":"Optional subdomain component. Use @ for the zone apex.","example":"@","type":"string"},"symbolicName":{"description":"Service label without the leading underscore. Stored records created before label validation may hold other values.","example":"sip","type":"string"},"weight":{"description":"SRV weight.","example":5,"maximum":65535,"minimum":0,"type":"integer"}},"required":["priority","weight","port","content","symbolicName","protocol"],"type":"object"},"type":{"const":"SRV","type":"string"},"value":{"example":"10 5 443 target.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"TXT record content. Submit raw content without surrounding quotes; embedded quotes are allowed.","example":"v=spf1 include:example.com ~all","maxLength":512,"minLength":1,"type":"string"}},"required":["content"],"type":"object"},"type":{"const":"TXT","type":"string"},"value":{"example":"v=spf1 include:example.com ~all","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"Authoritative nameserver hostname. A trailing dot is allowed and preserved.","example":"ns1.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"type":{"const":"NS","type":"string"},"value":{"example":"ns1.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"content":{"description":"ALIAS target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"type":{"const":"ALIAS","type":"string"},"value":{"example":"target.example.com","type":"string"}},"required":["type","fields"],"type":"object"}]},{"allOf":[{"properties":{"domain":{"description":"Fully qualified domain name of the record.","example":"www.example.com","type":"string"},"isProtected":{"description":"Whether the record is managed by DreamHost and cannot be modified directly. This field is authoritative for editability.","example":false,"type":"boolean"},"managedBy":{"description":"Extensible enum. Service responsible for managing the DNS record when `isProtected` is true. Null for records managed by the account holder.","examples":["hosting","email","googleWorkspace","mysql","serverAccess","nameServers","cdn","system",null],"type":["string","null"]},"name":{"description":"Record name relative to the requested domain. @ represents the zone apex.","example":"www","type":"string"},"value":{"description":"Canonical representation of the stored DNS record value. Use this exact value when identifying a record for update or deletion, rather than reconstructing it from fields.","type":"string"}},"required":["name","domain","value","isProtected","managedBy"],"type":"object"},{"properties":{"fields":{"properties":{"flag":{"description":"CAA flag.","example":0,"maximum":255,"minimum":0,"type":"integer"},"tag":{"description":"Extensible enum. CAA property tag.","examples":["issue","issuewild","issuemail","iodef"],"type":"string"},"value":{"description":"CAA property value.","example":"letsencrypt.org","minLength":1,"type":"string"}},"required":["flag","tag","value"],"type":"object"},"type":{"const":"CAA","type":"string"},"value":{"example":"0 issue \"letsencrypt.org\"","type":"string"}},"required":["type","fields"],"type":"object"}]}]},"type":"array"}},"required":["data"],"type":"object"}"##)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_1() -> ToolSpec {
    ToolSpec {
            name: "createDnsRecords".to_string(),
            description: "Create DNS records\n\nCreates one or more DNS records for a domain asynchronously. All records are validated before creation. If any record fails validation, the entire request is rejected. Returns a task that can be used to track the operation.\n\nMX record configuration is not currently supported by this endpoint and will be available soon.\n\n**Required permission:** `dns:write`. The serialized DNS record value must not exceed 512 characters.".to_string(),
            input_schema: serde_json::from_str(r##"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"records":{"description":"DNS records to create. Provide between 1 and 38 records per request, with no more than 30 records of the same type. Duplicate records, including records that become identical after normalization, are not allowed.","items":{"discriminator":{"mapping":{"A":"#/components/schemas/ARecordInput","AAAA":"#/components/schemas/AaaaRecordInput","ALIAS":"#/components/schemas/AliasRecordInput","CAA":"#/components/schemas/CaaRecordInput","CNAME":"#/components/schemas/CnameRecordInput","NAPTR":"#/components/schemas/NaptrRecordInput","NS":"#/components/schemas/NsRecordInput","PTR":"#/components/schemas/PtrRecordInput","SRV":"#/components/schemas/SrvRecordInput","TXT":"#/components/schemas/TxtRecordInput"},"propertyName":"type"},"oneOf":[{"additionalProperties":false,"properties":{"fields":{"properties":{"ip":{"description":"IPv4 address. CIDR notation is not supported.","example":"192.0.2.10","format":"ipv4","type":"string"}},"required":["ip"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"A","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"ip":{"description":"IPv6 address. CIDR notation is not supported.","example":"2001:db8::1","format":"ipv6","type":"string"}},"required":["ip"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"AAAA","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"Canonical target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. CNAME records cannot use @ at the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"not":{"const":"@"},"type":"string"},"type":{"const":"CNAME","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"NAPTR replacement value. The replacement may be .","example":"sip.example.com","minLength":1,"type":"string"},"flag":{"description":"NAPTR flags. Must contain one or more lowercase characters from: a, p, s, u.","example":"s","minLength":1,"pattern":"^[apsu]+$","type":"string"},"order":{"description":"NAPTR order value.","example":100,"maximum":65535,"minimum":0,"type":"integer"},"preference":{"description":"NAPTR preference value.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"regex":{"description":"NAPTR regular expression.","example":"","type":"string"},"service":{"description":"NAPTR service.","example":"SIP+D2U","minLength":1,"type":"string"}},"required":["order","preference","flag","service","regex","content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"NAPTR","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"PTR target.","example":"host.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"10","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"PTR","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"SRV target hostname. Use . to indicate that the service is unavailable.","example":"target.example.com","minLength":1,"type":"string"},"port":{"description":"SRV service port.","example":5060,"maximum":65535,"minimum":0,"type":"integer"},"priority":{"description":"SRV priority.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"protocol":{"description":"Protocol label without the leading underscore. Lowercase letters, digits, and internal hyphens only.","example":"tcp","pattern":"^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$","type":"string"},"sub":{"description":"Optional subdomain component. Use @ for the zone apex.","example":"@","type":"string"},"symbolicName":{"description":"Service label without the leading underscore. Lowercase letters, digits, and internal hyphens only.","example":"sip","pattern":"^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$","type":"string"},"weight":{"description":"SRV weight.","example":5,"maximum":65535,"minimum":0,"type":"integer"}},"required":["priority","weight","port","content","symbolicName","protocol"],"type":"object"},"type":{"const":"SRV","type":"string"}},"required":["type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"TXT record content. Submit raw content without surrounding quotes; embedded quotes are allowed.","example":"v=spf1 include:example.com ~all","maxLength":512,"minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"TXT","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"Authoritative nameserver hostname. A trailing dot is allowed and preserved.","example":"ns1.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"subdomain","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"NS","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"ALIAS target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the apex; subdomain names are also supported. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"ALIAS","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"flag":{"description":"CAA flag.","example":0,"maximum":255,"minimum":0,"type":"integer"},"tag":{"description":"CAA property tag.","enum":["issue","issuewild","issuemail","iodef"],"example":"issue","type":"string"},"value":{"description":"CAA property value.","example":"letsencrypt.org","minLength":1,"type":"string"}},"required":["flag","tag","value"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"CAA","type":"string"}},"required":["name","type","fields"],"type":"object"}]},"maxItems":38,"minItems":1,"type":"array","uniqueItems":true}},"required":["domain","records"],"type":"object"}"##)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/dns/{domain}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "records".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create DNS records".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_2() -> ToolSpec {
    ToolSpec {
            name: "updateDnsRecord".to_string(),
            description: "Update DNS record\n\nUpdates an existing DNS record asynchronously. The record type cannot be changed. Use the name, type, and canonical value returned by the API to identify the current record. Returns a task that can be used to track the operation.\n\nMX record configuration is not currently supported by this endpoint and will be available soon.\n\n**Required permission:** `dns:write`. The serialized DNS record value must not exceed 512 characters.".to_string(),
            input_schema: serde_json::from_str(r##"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"currentRecord":{"additionalProperties":false,"description":"Identify an existing record using the exact name, type, and value returned by List DNS records. Do not reconstruct the value from fields.","properties":{"name":{"description":"Name of the existing DNS record, relative to the requested domain. Use @ for the zone apex.","example":"www","type":"string"},"type":{"description":"DNS record types supported by create, update, and delete operations.","enum":["A","AAAA","CNAME","NAPTR","PTR","SRV","TXT","NS","ALIAS","CAA"],"type":"string"},"value":{"description":"Exact canonical value of the existing DNS record as returned by GET.","example":"192.0.2.10","type":"string"}},"required":["name","type","value"],"type":"object"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"newRecord":{"discriminator":{"mapping":{"A":"#/components/schemas/ARecordInput","AAAA":"#/components/schemas/AaaaRecordInput","ALIAS":"#/components/schemas/AliasRecordInput","CAA":"#/components/schemas/CaaRecordInput","CNAME":"#/components/schemas/CnameRecordInput","NAPTR":"#/components/schemas/NaptrRecordInput","NS":"#/components/schemas/NsRecordInput","PTR":"#/components/schemas/PtrRecordInput","SRV":"#/components/schemas/SrvRecordInput","TXT":"#/components/schemas/TxtRecordInput"},"propertyName":"type"},"oneOf":[{"additionalProperties":false,"properties":{"fields":{"properties":{"ip":{"description":"IPv4 address. CIDR notation is not supported.","example":"192.0.2.10","format":"ipv4","type":"string"}},"required":["ip"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"A","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"ip":{"description":"IPv6 address. CIDR notation is not supported.","example":"2001:db8::1","format":"ipv6","type":"string"}},"required":["ip"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"AAAA","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"Canonical target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. CNAME records cannot use @ at the zone apex. Supply a relative name, not a fully qualified name.","example":"www","maxLength":255,"minLength":1,"not":{"const":"@"},"type":"string"},"type":{"const":"CNAME","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"NAPTR replacement value. The replacement may be .","example":"sip.example.com","minLength":1,"type":"string"},"flag":{"description":"NAPTR flags. Must contain one or more lowercase characters from: a, p, s, u.","example":"s","minLength":1,"pattern":"^[apsu]+$","type":"string"},"order":{"description":"NAPTR order value.","example":100,"maximum":65535,"minimum":0,"type":"integer"},"preference":{"description":"NAPTR preference value.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"regex":{"description":"NAPTR regular expression.","example":"","type":"string"},"service":{"description":"NAPTR service.","example":"SIP+D2U","minLength":1,"type":"string"}},"required":["order","preference","flag","service","regex","content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"NAPTR","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"PTR target.","example":"host.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"10","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"PTR","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"SRV target hostname. Use . to indicate that the service is unavailable.","example":"target.example.com","minLength":1,"type":"string"},"port":{"description":"SRV service port.","example":5060,"maximum":65535,"minimum":0,"type":"integer"},"priority":{"description":"SRV priority.","example":10,"maximum":65535,"minimum":0,"type":"integer"},"protocol":{"description":"Protocol label without the leading underscore. Lowercase letters, digits, and internal hyphens only.","example":"tcp","pattern":"^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$","type":"string"},"sub":{"description":"Optional subdomain component. Use @ for the zone apex.","example":"@","type":"string"},"symbolicName":{"description":"Service label without the leading underscore. Lowercase letters, digits, and internal hyphens only.","example":"sip","pattern":"^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$","type":"string"},"weight":{"description":"SRV weight.","example":5,"maximum":65535,"minimum":0,"type":"integer"}},"required":["priority","weight","port","content","symbolicName","protocol"],"type":"object"},"type":{"const":"SRV","type":"string"}},"required":["type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"TXT record content. Submit raw content without surrounding quotes; embedded quotes are allowed.","example":"v=spf1 include:example.com ~all","maxLength":512,"minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"TXT","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"Authoritative nameserver hostname. A trailing dot is allowed and preserved.","example":"ns1.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"subdomain","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"NS","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"content":{"description":"ALIAS target hostname. A trailing dot is allowed and preserved.","example":"target.example.com","minLength":1,"type":"string"}},"required":["content"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the apex; subdomain names are also supported. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"ALIAS","type":"string"}},"required":["name","type","fields"],"type":"object"},{"additionalProperties":false,"properties":{"fields":{"properties":{"flag":{"description":"CAA flag.","example":0,"maximum":255,"minimum":0,"type":"integer"},"tag":{"description":"CAA property tag.","enum":["issue","issuewild","issuemail","iodef"],"example":"issue","type":"string"},"value":{"description":"CAA property value.","example":"letsencrypt.org","minLength":1,"type":"string"}},"required":["flag","tag","value"],"type":"object"},"name":{"description":"Record name relative to the requested domain. Use @ for the zone apex. Supply a relative name, not a fully qualified name.","example":"@","maxLength":255,"minLength":1,"type":"string"},"type":{"const":"CAA","type":"string"}},"required":["name","type","fields"],"type":"object"}]}},"required":["domain","currentRecord","newRecord"],"type":"object"}"##)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "/v1/dns/{domain}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "currentRecord".to_string(),
                    "newRecord".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Update DNS record".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_3() -> ToolSpec {
    ToolSpec {
            name: "deleteDnsRecord".to_string(),
            description: "Delete DNS record\n\nDeletes an existing DNS record asynchronously. Use the name, type, and canonical value returned by the API to identify the record. Returns a task that can be used to track the operation.\n\nMX record configuration is not currently supported by this endpoint and will be available soon.\n\n**Required permission:** `dns:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"record":{"additionalProperties":false,"description":"Identify an existing record using the exact name, type, and value returned by List DNS records. Do not reconstruct the value from fields.","properties":{"name":{"description":"Name of the existing DNS record, relative to the requested domain. Use @ for the zone apex.","example":"www","type":"string"},"type":{"description":"DNS record types supported by create, update, and delete operations.","enum":["A","AAAA","CNAME","NAPTR","PTR","SRV","TXT","NS","ALIAS","CAA"],"type":"string"},"value":{"description":"Exact canonical value of the existing DNS record as returned by GET.","example":"192.0.2.10","type":"string"}},"required":["name","type","value"],"type":"object"}},"required":["domain","record"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "/v1/dns/{domain}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "record".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Delete DNS record".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_4() -> ToolSpec {
    ToolSpec {
            name: "getCurrentApiIdentity".to_string(),
            description: "Get current API identity\n\nReturns the DreamHost account identifier, API key name, creation timestamp, and effective permissions associated with the authenticated request. Requires a valid API key but no additional permissions.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/me".to_string(),
                params: vec![
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Get current API identity".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"account":{"properties":{"id":{"description":"DreamHost account identifier.","example":"1234567","type":"string"}},"required":["id"],"type":"object"},"apiKey":{"properties":{"createdAt":{"description":"UTC timestamp when the API key was created, in RFC 3339 format.","example":"2026-09-15T10:30:00Z","format":"date-time","type":"string"},"name":{"description":"Display name of the API key.","example":"Production API","type":"string"},"permissions":{"description":"Effective permissions currently granted to this API key.","example":["dns:read","dns:write"],"items":{"type":"string"},"type":"array"}},"required":["name","createdAt","permissions"],"type":"object"}},"required":["account","apiKey"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_5() -> ToolSpec {
    ToolSpec {
            name: "getTask".to_string(),
            description: "Get task status\n\nReturns the current status of an asynchronous API operation associated with the authenticated account. Any valid API key belonging to that account can retrieve the task, regardless of which API key initiated the operation. Tasks belonging to other accounts are not disclosed and return 404 Not Found.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/tasks/{taskId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "taskId".to_string(),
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
                title: Some("Get task status".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_6() -> ToolSpec {
    ToolSpec {
            name: "getServer".to_string(),
            description: "Get server\n\nReturns details of a server associated with your DreamHost account. Only active servers with status `up` are returned. If the server is not available to your account or is not in the `up` state, a `404 Not Found` response is returned.\n\n**Required permission:** `servers:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/servers/{server}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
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
                title: Some("Get server".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"A server associated with your DreamHost account. Includes shared hosting servers used by your account.","properties":{"configuration":{"allOf":[{"additionalProperties":false,"description":"Current server configuration for Managed VPS and Dedicated servers, when available. Unavailable components are omitted. Configuration is omitted when no components are available. Supported updates depend on server type.","minProperties":1,"properties":{"php":{"additionalProperties":false,"description":"DreamHost PHP configuration management.","properties":{"managed":{"description":"Whether DreamHost manages the PHP configuration.","type":"boolean"}},"required":["managed"],"type":"object"},"users":{"additionalProperties":false,"description":"DreamHost SFTP/SSH user management.","properties":{"managed":{"description":"Whether DreamHost manages SFTP and SSH users on this server.","type":"boolean"}},"required":["managed"],"type":"object"},"webServer":{"additionalProperties":false,"description":"Current web server configuration. Read-only properties may be returned even when the server type does not allow changing them.","properties":{"httpPort":{"description":"Configured HTTP port for managed Apache or NGINX, when available. Omitted when unmanaged or when no web server is selected.","enum":[80,81],"type":"integer"},"managed":{"description":"Whether DreamHost manages the web server.","type":"boolean"},"phpVersion":{"description":"PHP version associated with managed NGINX, when available. Omitted for other web server types and unmanaged configurations. Omitted if the stored version cannot be normalized.","pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"type":{"description":"Extensible enum. Selected web server when managed by DreamHost and the type is known. Omitted when unmanaged. `none` is available only where supported.","examples":["apache","nginx","none"],"type":"string"}},"required":["managed"],"type":"object"}},"type":"object"}],"description":"Web server, PHP, and user-management configuration, when supported for the server."},"description":{"description":"Description of the server, or null when unset.","examples":["Production server"],"type":["string","null"]},"image":{"description":"Image template associated with the VPS, when available.","properties":{"id":{"description":"Image identifier.","examples":["ubuntu2204"],"maxLength":64,"minLength":1,"pattern":"^\\S+$","type":"string"}},"required":["id"],"type":"object"},"ip":{"description":"Server IPv4 address when available.","examples":["203.0.113.10"],"format":"ipv4","type":["string","null"]},"location":{"description":"Server location identifier, or null when unavailable or not recognized.","examples":["iad1"],"maxLength":64,"minLength":1,"type":["string","null"]},"name":{"description":"Server name used to identify the server in API requests.","examples":["vps61862"],"maxLength":32,"minLength":1,"type":"string"},"operatingSystem":{"description":"Server operating system, when available.","properties":{"name":{"description":"Operating system name.","examples":["Debian"],"type":"string"},"version":{"description":"Operating system version.","examples":["12"],"type":["string","null"]}},"required":["name","version"],"type":"object"},"resources":{"description":"Allocated server resources where meaningful and available. Values may be null, especially for shared hosting.","properties":{"cpuCount":{"examples":[2],"minimum":0,"type":["integer","null"]},"diskBytes":{"examples":[85899345920],"minimum":0,"type":["integer","null"]},"ramBytes":{"examples":[2147483648],"minimum":0,"type":["integer","null"]}},"required":["cpuCount","ramBytes","diskBytes"],"type":"object"},"serverUserCapacity":{"description":"Server user capacity for the selected server, based on the applicable hosting plan and the same counting rules used for server user creation. Capacity reflects current usage and does not reserve a slot.","properties":{"limit":{"description":"Maximum number of server users allowed, or null when unlimited.","examples":[10,null],"minimum":0,"type":["integer","null"]},"remaining":{"description":"Number of additional server users that can be created based on current capacity, or null when unlimited. Returns zero when the limit has been reached or exceeded.","examples":[3,0,null],"minimum":0,"type":["integer","null"]},"used":{"description":"Number of server users counted toward the limit.","examples":[7],"minimum":0,"type":"integer"}},"required":["limit","used","remaining"],"type":"object"},"serviceInstanceId":{"allOf":[{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}],"description":"Identifier of the service instance associated with this server. Use it to find the related subscription and plan details. Multiple servers can share the same service instance."},"status":{"description":"Current server status. Only servers with status `up` are returned. This status does not indicate the progress of asynchronous operations, such as a VPS reset.","enum":["up"],"examples":["up"],"type":"string"},"type":{"description":"Extensible enum. Type of hosting server.","examples":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"type":"string"}},"required":["name","type","status","serviceInstanceId","ip","location","description","resources"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_7() -> ToolSpec {
    ToolSpec {
            name: "updateServer".to_string(),
            description: "Update server\n\nUpdates the description of a server associated with your account.\n\n**Required permission:** `servers:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"description":{"description":"Description to assign to the server. An empty or whitespace-only string removes the description.","example":"Production server","maxLength":128,"pattern":"^[\\u0020-\\u007E\\u00A0-\\u00FF]*$","type":"string"},"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server","description"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "/v1/servers/{server}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Path,
                    },
                ],
                body_fields: vec![
                    "description".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Update server".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"A server associated with your DreamHost account. Includes shared hosting servers used by your account.","properties":{"configuration":{"allOf":[{"additionalProperties":false,"description":"Current server configuration for Managed VPS and Dedicated servers, when available. Unavailable components are omitted. Configuration is omitted when no components are available. Supported updates depend on server type.","minProperties":1,"properties":{"php":{"additionalProperties":false,"description":"DreamHost PHP configuration management.","properties":{"managed":{"description":"Whether DreamHost manages the PHP configuration.","type":"boolean"}},"required":["managed"],"type":"object"},"users":{"additionalProperties":false,"description":"DreamHost SFTP/SSH user management.","properties":{"managed":{"description":"Whether DreamHost manages SFTP and SSH users on this server.","type":"boolean"}},"required":["managed"],"type":"object"},"webServer":{"additionalProperties":false,"description":"Current web server configuration. Read-only properties may be returned even when the server type does not allow changing them.","properties":{"httpPort":{"description":"Configured HTTP port for managed Apache or NGINX, when available. Omitted when unmanaged or when no web server is selected.","enum":[80,81],"type":"integer"},"managed":{"description":"Whether DreamHost manages the web server.","type":"boolean"},"phpVersion":{"description":"PHP version associated with managed NGINX, when available. Omitted for other web server types and unmanaged configurations. Omitted if the stored version cannot be normalized.","pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"type":{"description":"Extensible enum. Selected web server when managed by DreamHost and the type is known. Omitted when unmanaged. `none` is available only where supported.","examples":["apache","nginx","none"],"type":"string"}},"required":["managed"],"type":"object"}},"type":"object"}],"description":"Web server, PHP, and user-management configuration, when supported for the server."},"description":{"description":"Description of the server, or null when unset.","examples":["Production server"],"type":["string","null"]},"image":{"description":"Image template associated with the VPS, when available.","properties":{"id":{"description":"Image identifier.","examples":["ubuntu2204"],"maxLength":64,"minLength":1,"pattern":"^\\S+$","type":"string"}},"required":["id"],"type":"object"},"ip":{"description":"Server IPv4 address when available.","examples":["203.0.113.10"],"format":"ipv4","type":["string","null"]},"location":{"description":"Server location identifier, or null when unavailable or not recognized.","examples":["iad1"],"maxLength":64,"minLength":1,"type":["string","null"]},"name":{"description":"Server name used to identify the server in API requests.","examples":["vps61862"],"maxLength":32,"minLength":1,"type":"string"},"operatingSystem":{"description":"Server operating system, when available.","properties":{"name":{"description":"Operating system name.","examples":["Debian"],"type":"string"},"version":{"description":"Operating system version.","examples":["12"],"type":["string","null"]}},"required":["name","version"],"type":"object"},"resources":{"description":"Allocated server resources where meaningful and available. Values may be null, especially for shared hosting.","properties":{"cpuCount":{"examples":[2],"minimum":0,"type":["integer","null"]},"diskBytes":{"examples":[85899345920],"minimum":0,"type":["integer","null"]},"ramBytes":{"examples":[2147483648],"minimum":0,"type":["integer","null"]}},"required":["cpuCount","ramBytes","diskBytes"],"type":"object"},"serverUserCapacity":{"description":"Server user capacity for the selected server, based on the applicable hosting plan and the same counting rules used for server user creation. Capacity reflects current usage and does not reserve a slot.","properties":{"limit":{"description":"Maximum number of server users allowed, or null when unlimited.","examples":[10,null],"minimum":0,"type":["integer","null"]},"remaining":{"description":"Number of additional server users that can be created based on current capacity, or null when unlimited. Returns zero when the limit has been reached or exceeded.","examples":[3,0,null],"minimum":0,"type":["integer","null"]},"used":{"description":"Number of server users counted toward the limit.","examples":[7],"minimum":0,"type":"integer"}},"required":["limit","used","remaining"],"type":"object"},"serviceInstanceId":{"allOf":[{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}],"description":"Identifier of the service instance associated with this server. Use it to find the related subscription and plan details. Multiple servers can share the same service instance."},"status":{"description":"Current server status. Only servers with status `up` are returned. This status does not indicate the progress of asynchronous operations, such as a VPS reset.","enum":["up"],"examples":["up"],"type":"string"},"type":{"description":"Extensible enum. Type of hosting server.","examples":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"type":"string"}},"required":["name","type","status","serviceInstanceId","ip","location","description","resources"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_8() -> ToolSpec {
    ToolSpec {
            name: "listServerPhpVersions".to_string(),
            description: "List PHP versions\n\nReturns PHP versions available for website configuration on the specified server, including legacy version indicators and the recommended PHP version when available. Supports Shared Hosting, Web Hosting, Managed VPS, Dedicated servers, and DreamPress. Other server types do not support this operation.\n\n**Required permission:** `servers:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/servers/{server}/php-versions".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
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
                title: Some("List PHP versions".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"additionalProperties":false,"properties":{"recommended":{"description":"Recommended PHP version for the server. When non-null, it matches a version in versions. Null if no recommended version is available.","example":"8.4","pattern":"^[0-9]+\\.[0-9]+$","type":["string","null"]},"versions":{"description":"PHP versions available for website configuration on the server, including available legacy versions. Sorted numerically by major and minor version in descending order. Each version appears once.","items":{"additionalProperties":false,"properties":{"isLegacy":{"description":"Whether DreamHost classifies this PHP version as legacy.","type":"boolean"},"version":{"description":"PHP version in major.minor format.","example":"8.4","pattern":"^[0-9]+\\.[0-9]+$","type":"string"}},"required":["version","isLegacy"],"type":"object"},"type":"array","uniqueItems":true}},"required":["versions","recommended"],"type":"object"}},"required":["data"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_9() -> ToolSpec {
    ToolSpec {
            name: "restartServer".to_string(),
            description: "Restart server\n\nRestarts a Managed VPS, VPS, or Dedicated server. The server may be temporarily unavailable during the restart.\n\n**Rate limits:** By default, 10 requests per hour per account, across all servers.\n\n**Required permission:** `servers:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/servers/{server}/restart".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Restart server".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_10() -> ToolSpec {
    ToolSpec {
            name: "powerCycleServer".to_string(),
            description: "Power cycle server\n\nPower cycles a Dedicated server using its power controls. This interrupts running processes and may cause downtime.\n\n**Rate limits:** By default, 5 requests per hour per account, across all servers.\n\n**Required permission:** `servers:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/servers/{server}/power-cycle".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Power cycle server".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_11() -> ToolSpec {
    ToolSpec {
            name: "reloadServerHttpService".to_string(),
            description: "Reload server HTTP service\n\nReloads the Apache or NGINX web server without restarting the server. Available for Managed VPS and Dedicated servers. Active connections may be briefly interrupted.\n\n**Rate limits:** By default, 30 requests per hour per account, across all servers.\n\n**Required permission:** `servers:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/servers/{server}/http/reload".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Reload server HTTP service".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_12() -> ToolSpec {
    ToolSpec {
            name: "listServerUsers".to_string(),
            description: "List server users\n\nReturns server users associated with your DreamHost account. Filter results by username, type, server, or website. Results are sorted by username in ascending order, with the server user ID used to ensure consistent pagination. Connection methods indicate supported protocols, not current server availability.\n\n**Required permission:** `server-users:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"items":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"},"server":{"items":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"type":{"items":{"enum":["sftp","shell","admin","ftp","anonftp"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"username":{"items":{"maxLength":32,"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/server-users".to_string(),
                params: vec![
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "username".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "type".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "domain".to_string(),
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
                title: Some("List server users".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"connection":{"properties":{"host":{"description":"Hostname used to connect to the server.","minLength":1,"type":"string"},"protocols":{"description":"Supported connection protocols. Availability is not checked in real time.","items":{"properties":{"port":{"description":"Port used by this configured protocol.","maximum":65535,"minimum":1,"type":"integer"},"type":{"description":"Extensible enum. Configured connection protocol. FTP denotes unencrypted FTP, not FTPS.","examples":["ftp","sftp","ssh"],"type":"string"}},"required":["type","port"],"type":"object"},"minItems":1,"type":"array","uniqueItems":true}},"required":["host","protocols"],"type":"object"},"ftpEnabled":{"description":"Whether FTP access on port 21 is enabled for this server user. SFTP and SSH access are controlled separately.","type":"boolean"},"homeDirectory":{"description":"Home directory, if available.","type":["string","null"]},"id":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"server":{"description":"Server where the user is hosted.","maxLength":32,"minLength":1,"type":"string"},"shell":{"description":"Extensible enum. Configured interactive shell, or null for users without interactive shell access.","examples":["bash","tcsh","ksh","zsh",null],"type":["string","null"]},"type":{"description":"Extensible enum. Server user type.","examples":["sftp","shell","admin","ftp","anonftp"],"type":"string"},"username":{"description":"Username used to access the server.","maxLength":32,"minLength":1,"type":"string"}},"required":["id","username","type","shell","server","homeDirectory","connection","ftpEnabled"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_13() -> ToolSpec {
    ToolSpec {
            name: "createServerUser".to_string(),
            description: "Create server user\n\nCreates an SFTP or shell user on a supported DreamHost hosting server, subject to the server user limit of the hosting plan. Shell users must specify a shell; SFTP users cannot specify one. The operation is asynchronous and returns a task to track its progress.\n\n**Required permission:** `server-users:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"allOf":[{"if":{"properties":{"type":{"enum":["shell"]}},"required":["type"]},"then":{"required":["shell"]}},{"if":{"properties":{"type":{"enum":["sftp"]}},"required":["type"]},"then":{"not":{"required":["shell"]}}}],"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"password":{"description":"Password must contain 8–31 printable ASCII characters without leading or trailing spaces. Common, predictable, username-based, and compromised passwords are not accepted. Replace the example value with your own strong, unique password before submitting the request.","example":"<YOUR_PASSWORD>","maxLength":31,"minLength":8,"pattern":"^(?! )[\\x20-\\x7E]+(?<! )$","type":"string"},"server":{"description":"Server where the user is created.","example":"vps61862","maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"shell":{"description":"Login shell. Required for shell users; not allowed for SFTP users.","enum":["bash","zsh","tcsh","ksh"],"example":"bash","type":"string"},"type":{"description":"Server user type.","enum":["sftp","shell"],"example":"shell","type":"string"},"username":{"description":"Username used to access the server.","example":"customuser","maxLength":32,"minLength":2,"pattern":"^[a-z][A-Za-z0-9_]{1,31}$","type":"string"}},"required":["username","type","server","password"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/server-users".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "username".to_string(),
                    "type".to_string(),
                    "server".to_string(),
                    "password".to_string(),
                    "shell".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create server user".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_14() -> ToolSpec {
    ToolSpec {
            name: "getServerUser".to_string(),
            description: "Get server user\n\nReturns a server user by its unique ID within your DreamHost account.\n\n**Required permission:** `server-users:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["serverUserId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/server-users/{serverUserId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "serverUserId".to_string(),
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
                title: Some("Get server user".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"connection":{"properties":{"host":{"description":"Hostname used to connect to the server.","minLength":1,"type":"string"},"protocols":{"description":"Supported connection protocols. Availability is not checked in real time.","items":{"properties":{"port":{"description":"Port used by this configured protocol.","maximum":65535,"minimum":1,"type":"integer"},"type":{"description":"Extensible enum. Configured connection protocol. FTP denotes unencrypted FTP, not FTPS.","examples":["ftp","sftp","ssh"],"type":"string"}},"required":["type","port"],"type":"object"},"minItems":1,"type":"array","uniqueItems":true}},"required":["host","protocols"],"type":"object"},"ftpEnabled":{"description":"Whether FTP access on port 21 is enabled for this server user. SFTP and SSH access are controlled separately.","type":"boolean"},"homeDirectory":{"description":"Home directory, if available.","type":["string","null"]},"id":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"server":{"description":"Server where the user is hosted.","maxLength":32,"minLength":1,"type":"string"},"shell":{"description":"Extensible enum. Configured interactive shell, or null for users without interactive shell access.","examples":["bash","tcsh","ksh","zsh",null],"type":["string","null"]},"type":{"description":"Extensible enum. Server user type.","examples":["sftp","shell","admin","ftp","anonftp"],"type":"string"},"username":{"description":"Username used to access the server.","maxLength":32,"minLength":1,"type":"string"}},"required":["id","username","type","shell","server","homeDirectory","connection","ftpEnabled"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_15() -> ToolSpec {
    ToolSpec {
            name: "updateServerUser".to_string(),
            description: "Update server user\n\nUpdates the access type, login shell, or FTP access on port 21 for an existing server user. Only SFTP and shell users can be updated. Disabling FTP does not disable SFTP or SSH. When changing from SFTP to shell without specifying a shell, Bash is selected by default. When changes are required, the operation is asynchronous and returns a task to track its progress. If the requested configuration already matches the current configuration after validation and normalization, no task is created and HTTP 204 No Content is returned.\n\n**Required permission:** `server-users:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"anyOf":[{"required":["type"]},{"required":["shell"]},{"required":["ftpEnabled"]}],"if":{"properties":{"type":{"enum":["sftp"]}},"required":["type"]},"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"ftpEnabled":{"description":"Whether unencrypted FTP access on port 21 is enabled for this server user. Set to false to disable FTP access without affecting SFTP or SSH.","example":false,"type":"boolean"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"shell":{"description":"Login shell. Available only for shell users. Changing from SFTP to shell defaults to bash.","enum":["bash","zsh","tcsh","ksh"],"example":"zsh","type":"string"},"type":{"description":"Server user type.","enum":["sftp","shell"],"example":"shell","type":"string"}},"required":["serverUserId"],"then":{"not":{"required":["shell"]}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PATCH".to_string(),
                path_template: "/v1/server-users/{serverUserId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "serverUserId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "type".to_string(),
                    "shell".to_string(),
                    "ftpEnabled".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Update server user".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_16() -> ToolSpec {
    ToolSpec {
            name: "deleteServerUser".to_string(),
            description: "Delete server user\n\nDeletes a server user and revokes their server login access. Files and home directories are preserved. Server users assigned to websites cannot be deleted until those associations are removed. The operation is asynchronous and returns a task to track its progress.\n\n**Required permission:** `server-users:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["serverUserId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "/v1/server-users/{serverUserId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "serverUserId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Delete server user".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_17() -> ToolSpec {
    ToolSpec {
            name: "changeServerUserPassword".to_string(),
            description: "Change server user password\n\nChanges the password of an existing server user. Supported user types are SFTP, shell, admin, FTP, and anonymous FTP. The operation is asynchronous and returns a task to track its progress.\n\n**Required permission:** `server-users:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"password":{"description":"Password must contain 8–31 printable ASCII characters without leading or trailing spaces. Common, predictable, username-based, and compromised passwords are not accepted. Replace the example value with your own strong, unique password before submitting the request.","example":"<YOUR_PASSWORD>","maxLength":31,"minLength":8,"pattern":"^(?! )[\\x20-\\x7E]+(?<! )$","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["serverUserId","password"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "/v1/server-users/{serverUserId}/password".to_string(),
                params: vec![
                    ParamBinding {
                        name: "serverUserId".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "password".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Change server user password".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_18() -> ToolSpec {
    ToolSpec {
            name: "listServers".to_string(),
            description: "List servers\n\nLists servers associated with your DreamHost account. Only active servers with status `up` are included. Servers that are still being provisioned are not included.\n\n**Required permission:** `servers:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"},"server":{"items":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"sort":{"default":"name:asc","enum":["name:asc","name:desc","type:asc","type:desc"],"type":"string"},"sshKeyId":{"items":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"type":{"items":{"description":"Type of hosting server.","enum":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"examples":["managed_vps"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/servers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "sort".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "type".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "sshKeyId".to_string(),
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
                title: Some("List servers".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"description":"A server associated with your DreamHost account. Includes shared hosting servers used by your account.","properties":{"configuration":{"allOf":[{"additionalProperties":false,"description":"Current server configuration for Managed VPS and Dedicated servers, when available. Unavailable components are omitted. Configuration is omitted when no components are available. Supported updates depend on server type.","minProperties":1,"properties":{"php":{"additionalProperties":false,"description":"DreamHost PHP configuration management.","properties":{"managed":{"description":"Whether DreamHost manages the PHP configuration.","type":"boolean"}},"required":["managed"],"type":"object"},"users":{"additionalProperties":false,"description":"DreamHost SFTP/SSH user management.","properties":{"managed":{"description":"Whether DreamHost manages SFTP and SSH users on this server.","type":"boolean"}},"required":["managed"],"type":"object"},"webServer":{"additionalProperties":false,"description":"Current web server configuration. Read-only properties may be returned even when the server type does not allow changing them.","properties":{"httpPort":{"description":"Configured HTTP port for managed Apache or NGINX, when available. Omitted when unmanaged or when no web server is selected.","enum":[80,81],"type":"integer"},"managed":{"description":"Whether DreamHost manages the web server.","type":"boolean"},"phpVersion":{"description":"PHP version associated with managed NGINX, when available. Omitted for other web server types and unmanaged configurations. Omitted if the stored version cannot be normalized.","pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"type":{"description":"Extensible enum. Selected web server when managed by DreamHost and the type is known. Omitted when unmanaged. `none` is available only where supported.","examples":["apache","nginx","none"],"type":"string"}},"required":["managed"],"type":"object"}},"type":"object"}],"description":"Web server, PHP, and user-management configuration, when supported for the server."},"description":{"description":"Description of the server, or null when unset.","examples":["Production server"],"type":["string","null"]},"image":{"description":"Image template associated with the VPS, when available.","properties":{"id":{"description":"Image identifier.","examples":["ubuntu2204"],"maxLength":64,"minLength":1,"pattern":"^\\S+$","type":"string"}},"required":["id"],"type":"object"},"ip":{"description":"Server IPv4 address when available.","examples":["203.0.113.10"],"format":"ipv4","type":["string","null"]},"location":{"description":"Server location identifier, or null when unavailable or not recognized.","examples":["iad1"],"maxLength":64,"minLength":1,"type":["string","null"]},"name":{"description":"Server name used to identify the server in API requests.","examples":["vps61862"],"maxLength":32,"minLength":1,"type":"string"},"operatingSystem":{"description":"Server operating system, when available.","properties":{"name":{"description":"Operating system name.","examples":["Debian"],"type":"string"},"version":{"description":"Operating system version.","examples":["12"],"type":["string","null"]}},"required":["name","version"],"type":"object"},"resources":{"description":"Allocated server resources where meaningful and available. Values may be null, especially for shared hosting.","properties":{"cpuCount":{"examples":[2],"minimum":0,"type":["integer","null"]},"diskBytes":{"examples":[85899345920],"minimum":0,"type":["integer","null"]},"ramBytes":{"examples":[2147483648],"minimum":0,"type":["integer","null"]}},"required":["cpuCount","ramBytes","diskBytes"],"type":"object"},"serverUserCapacity":{"description":"Server user capacity for the selected server, based on the applicable hosting plan and the same counting rules used for server user creation. Capacity reflects current usage and does not reserve a slot.","properties":{"limit":{"description":"Maximum number of server users allowed, or null when unlimited.","examples":[10,null],"minimum":0,"type":["integer","null"]},"remaining":{"description":"Number of additional server users that can be created based on current capacity, or null when unlimited. Returns zero when the limit has been reached or exceeded.","examples":[3,0,null],"minimum":0,"type":["integer","null"]},"used":{"description":"Number of server users counted toward the limit.","examples":[7],"minimum":0,"type":"integer"}},"required":["limit","used","remaining"],"type":"object"},"serviceInstanceId":{"allOf":[{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}],"description":"Identifier of the service instance associated with this server. Use it to find the related subscription and plan details. Multiple servers can share the same service instance."},"status":{"description":"Current server status. Only servers with status `up` are returned. This status does not indicate the progress of asynchronous operations, such as a VPS reset.","enum":["up"],"examples":["up"],"type":"string"},"type":{"description":"Extensible enum. Type of hosting server.","examples":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"type":"string"}},"required":["name","type","status","serviceInstanceId","ip","location","description","resources"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_19() -> ToolSpec {
    ToolSpec {
            name: "getServerMetrics".to_string(),
            description: "Get server metrics\n\nReturns available CPU, memory, and disk usage measurements for a server over the selected period. Available metrics vary by server type. Shared hosting measurements represent your account’s users on the shared server, not the entire physical server.\n\n**Required permission:** `servers:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"period":{"default":"latest","enum":["latest","1d","7d","14d"],"type":"string"},"server":{"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"}},"required":["server"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/servers/{server}/metrics".to_string(),
                params: vec![
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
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
                title: Some("Get server metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Server usage measurements for the selected period.","properties":{"metrics":{"description":"Available usage measurements for the server. Metrics not supported for this server type are omitted; supported metrics without readings are empty arrays. Shared hosting measurements represent the account’s server users on the shared server, not the entire physical server.","properties":{"cpu":{"items":{"description":"CPU usage measurement.","properties":{"timestamp":{"description":"Measurement timestamp in UTC.","format":"date-time","type":"string"},"usagePercent":{"description":"CPU utilization percentage.","format":"double","type":"number"}},"required":["timestamp","usagePercent"],"type":"object"},"type":"array"},"disk":{"items":{"description":"Disk usage measurement.","properties":{"timestamp":{"description":"Measurement timestamp in UTC.","format":"date-time","type":"string"},"usedBytes":{"description":"Used disk space in bytes; null when the reading is unavailable.","format":"int64","type":["integer","null"]}},"required":["timestamp","usedBytes"],"type":"object"},"type":"array"},"memory":{"items":{"description":"Memory usage measurement.","properties":{"timestamp":{"description":"Measurement timestamp in UTC.","format":"date-time","type":"string"},"usedBytes":{"description":"Used memory in bytes; null when the reading is unavailable.","format":"int64","type":["integer","null"]}},"required":["timestamp","usedBytes"],"type":"object"},"type":"array"}},"type":"object"},"period":{"description":"Requested metrics period.","enum":["latest","1d","7d","14d"],"type":"string"},"server":{"description":"Server name.","example":"vps61862","maxLength":32,"minLength":1,"type":"string"}},"required":["server","period","metrics"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_20() -> ToolSpec {
    ToolSpec {
            name: "getWebsitePerformanceOverview".to_string(),
            description: "Get website performance overview\n\nReturns website performance scores, trends, and historical results for a selected device. Scores range from 0 to 100, with higher scores indicating better results. Measurements are generated using Google Lighthouse. Performance features are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-performance:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"device":{"description":"Device profile used for Lighthouse scans.","enum":["desktop","mobile"],"type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain","device"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/performance".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "device".to_string(),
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
                title: Some("Get website performance overview".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Website performance overview with Lighthouse category scores, trends, and historical results.","properties":{"history":{"items":{"properties":{"location":{"description":"Extensible enum. Supported Lighthouse scan location.","examples":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"reportType":{"description":"Extensible enum. Origin of the performance scan.","examples":["manual","scheduled"],"type":"string"},"scores":{"description":"Google Lighthouse category scores on a scale from 0 to 100. Higher scores indicate better results. Unavailable category scores are omitted.","properties":{"accessibility":{"description":"Google Lighthouse Accessibility score on a scale from 0 to 100. Higher scores indicate better results in automated accessibility checks.","example":86,"maximum":100,"minimum":0,"type":"number"},"bestPractices":{"description":"Google Lighthouse Best Practices score on a scale from 0 to 100. Higher scores indicate better adherence to recommended web development practices.","example":86,"maximum":100,"minimum":0,"type":"number"},"performance":{"description":"Google Lighthouse Performance score on a scale from 0 to 100. Higher scores indicate better page performance.","example":86,"maximum":100,"minimum":0,"type":"number"},"seo":{"description":"Google Lighthouse SEO score on a scale from 0 to 100. Higher scores indicate better results in automated search engine optimization checks.","example":86,"maximum":100,"minimum":0,"type":"number"}},"type":"object"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","location","reportType","scores"],"type":"object"},"type":"array"},"locationOverTime":{"properties":{"series":{"items":{"properties":{"metricName":{"description":"Extensible enum. Supported Lighthouse scan location.","examples":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"points":{"items":{"properties":{"score":{"description":"Score on a scale from 0 to 100 for the containing performance series. Higher scores indicate better results.","example":86,"maximum":100,"minimum":0,"type":"number"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","score"],"type":"object"},"type":"array"}},"required":["metricName","points"],"type":"object"},"type":"array"}},"required":["series"],"type":"object"},"locations":{"items":{"description":"Extensible enum. Supported Lighthouse scan location.","examples":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"type":"array"},"overview":{"properties":{"overallScore":{"description":"Google Lighthouse category scores on a scale from 0 to 100. Higher scores indicate better results. Unavailable category scores are omitted.","properties":{"accessibility":{"description":"Google Lighthouse Accessibility score on a scale from 0 to 100. Higher scores indicate better results in automated accessibility checks.","example":86,"maximum":100,"minimum":0,"type":"number"},"bestPractices":{"description":"Google Lighthouse Best Practices score on a scale from 0 to 100. Higher scores indicate better adherence to recommended web development practices.","example":86,"maximum":100,"minimum":0,"type":"number"},"performance":{"description":"Google Lighthouse Performance score on a scale from 0 to 100. Higher scores indicate better page performance.","example":86,"maximum":100,"minimum":0,"type":"number"},"seo":{"description":"Google Lighthouse SEO score on a scale from 0 to 100. Higher scores indicate better results in automated search engine optimization checks.","example":86,"maximum":100,"minimum":0,"type":"number"}},"type":"object"},"trends":{"description":"Percentage change in Lighthouse category scores between recent and previous scans, averaged across test locations. Categories are omitted when comparable scan history or category scores are unavailable.","properties":{"accessibility":{"description":"Percentage change in the Lighthouse category score.","type":"number"},"bestPractices":{"description":"Percentage change in the Lighthouse category score.","type":"number"},"performance":{"description":"Percentage change in the Lighthouse category score.","type":"number"},"seo":{"description":"Percentage change in the Lighthouse category score.","type":"number"}},"type":"object"}},"required":["overallScore","trends"],"type":"object"},"scoreOverTime":{"properties":{"series":{"items":{"properties":{"metricName":{"description":"Extensible enum. Lighthouse category.","examples":["performance","accessibility","bestPractices","seo"],"type":"string"},"points":{"items":{"properties":{"score":{"description":"Score on a scale from 0 to 100 for the containing performance series. Higher scores indicate better results.","example":86,"maximum":100,"minimum":0,"type":"number"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","score"],"type":"object"},"type":"array"}},"required":["metricName","points"],"type":"object"},"type":"array"}},"required":["series"],"type":"object"}},"required":["locations","overview","scoreOverTime","locationOverTime","history"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_21() -> ToolSpec {
    ToolSpec {
            name: "listWebsitePerformanceReports".to_string(),
            description: "List website performance reports\n\nReturns website performance reports from different devices and test locations, ordered from newest to oldest. Results are returned in variable-size pages. Omit `cursor` to retrieve the newest reports, then pass `nextCursor` as `cursor` to retrieve older reports. A null `nextCursor` indicates that no additional pages are available. Performance features are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-performance:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"cursor":{"minLength":1,"type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/performance/reports".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "cursor".to_string(),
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
                title: Some("List website performance reports".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"nextCursor":{"description":"Opaque cursor to retrieve older reports. Null when no additional pages are available.","minLength":1,"type":["string","null"]},"reports":{"description":"Performance reports ordered by timestamp from newest to oldest. Page sizes vary and cannot be controlled by the client.","items":{"description":"One Lighthouse report for one device and one scan location. Timestamp, device and location together identify a report; no universal report ID is available.","properties":{"device":{"description":"Extensible enum. Device profile used for Lighthouse scans.","examples":["desktop","mobile"],"type":"string"},"location":{"description":"Extensible enum. Supported Lighthouse scan location.","examples":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"reportType":{"description":"Extensible enum. Origin of the performance scan.","examples":["manual","scheduled"],"type":"string"},"scores":{"description":"Google Lighthouse category scores on a scale from 0 to 100. Higher scores indicate better results. Unavailable category scores are omitted.","properties":{"accessibility":{"description":"Google Lighthouse Accessibility score on a scale from 0 to 100. Higher scores indicate better results in automated accessibility checks.","example":86,"maximum":100,"minimum":0,"type":"number"},"bestPractices":{"description":"Google Lighthouse Best Practices score on a scale from 0 to 100. Higher scores indicate better adherence to recommended web development practices.","example":86,"maximum":100,"minimum":0,"type":"number"},"performance":{"description":"Google Lighthouse Performance score on a scale from 0 to 100. Higher scores indicate better page performance.","example":86,"maximum":100,"minimum":0,"type":"number"},"seo":{"description":"Google Lighthouse SEO score on a scale from 0 to 100. Higher scores indicate better results in automated search engine optimization checks.","example":86,"maximum":100,"minimum":0,"type":"number"}},"type":"object"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","reportType","location","device","scores"],"type":"object"},"type":"array"}},"required":["reports","nextCursor"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_22() -> ToolSpec {
    ToolSpec {
            name: "getWebsitePerformanceReport".to_string(),
            description: "Get website performance report\n\nReturns detailed results for a website performance report, selected by scan timestamp, device, and location. Reports include Google Lighthouse scores and available audit metrics, such as First Contentful Paint (FCP), Largest Contentful Paint (LCP), Total Blocking Time (TBT), Cumulative Layout Shift (CLS), and Speed Index. Performance features are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-performance:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"device":{"description":"Device profile used for Lighthouse scans.","enum":["desktop","mobile"],"type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"location":{"description":"Supported Lighthouse scan location.","enum":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"timestamp":{"format":"date-time","type":"string"}},"required":["domain","timestamp","device","location"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/performance/reports/{timestamp}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "timestamp".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "device".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "location".to_string(),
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
                title: Some("Get website performance report".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Detailed Google Lighthouse report for the selected device, test location, and timestamp. Includes category scores and available performance audits. Results are based on automated tests, not real-user measurements.","properties":{"audits":{"description":"Lighthouse audit results grouped by type, including metrics, insights, diagnostics, passed audits, and audits that do not apply.","properties":{"diagnostic":{"items":{"additionalProperties":true,"description":"Lighthouse audit result. Available details vary by audit and Lighthouse version.","properties":{"description":{"type":"string"},"displayValue":{"type":["string","null"]},"id":{"type":"string"},"numericValue":{"description":"Original numeric audit value, in the unit defined by the Lighthouse audit.","type":["number","null"]},"title":{"type":"string"}},"required":["id","numericValue","displayValue"],"type":"object"},"type":"array"},"insights":{"items":{"additionalProperties":true,"description":"Lighthouse audit result. Available details vary by audit and Lighthouse version.","properties":{"description":{"type":"string"},"displayValue":{"type":["string","null"]},"id":{"type":"string"},"numericValue":{"description":"Original numeric audit value, in the unit defined by the Lighthouse audit.","type":["number","null"]},"title":{"type":"string"}},"required":["id","numericValue","displayValue"],"type":"object"},"type":"array"},"metrics":{"items":{"additionalProperties":true,"description":"Lighthouse audit result. Available details vary by audit and Lighthouse version.","properties":{"description":{"type":"string"},"displayValue":{"type":["string","null"]},"id":{"type":"string"},"numericValue":{"description":"Original numeric audit value, in the unit defined by the Lighthouse audit.","type":["number","null"]},"title":{"type":"string"}},"required":["id","numericValue","displayValue"],"type":"object"},"type":"array"},"notApplicable":{"items":{"additionalProperties":true,"description":"Lighthouse audit result. Available details vary by audit and Lighthouse version.","properties":{"description":{"type":"string"},"displayValue":{"type":["string","null"]},"id":{"type":"string"},"numericValue":{"description":"Original numeric audit value, in the unit defined by the Lighthouse audit.","type":["number","null"]},"title":{"type":"string"}},"required":["id","numericValue","displayValue"],"type":"object"},"type":"array"},"passedAudits":{"items":{"additionalProperties":true,"description":"Lighthouse audit result. Available details vary by audit and Lighthouse version.","properties":{"description":{"type":"string"},"displayValue":{"type":["string","null"]},"id":{"type":"string"},"numericValue":{"description":"Original numeric audit value, in the unit defined by the Lighthouse audit.","type":["number","null"]},"title":{"type":"string"}},"required":["id","numericValue","displayValue"],"type":"object"},"type":"array"}},"required":["metrics","insights","diagnostic","passedAudits","notApplicable"],"type":"object"},"device":{"description":"Extensible enum. Device profile used for Lighthouse scans.","examples":["desktop","mobile"],"type":"string"},"lighthouseVersion":{"type":"string"},"location":{"description":"Extensible enum. Supported Lighthouse scan location.","examples":["us_west_2","ap_southeast_1","us_east_1","eu_central_1"],"type":"string"},"reportType":{"description":"Extensible enum. Origin of the performance scan.","examples":["manual","scheduled"],"type":"string"},"scores":{"description":"Google Lighthouse category scores on a scale from 0 to 100. Higher scores indicate better results. Unavailable category scores are omitted.","properties":{"accessibility":{"description":"Google Lighthouse Accessibility score on a scale from 0 to 100. Higher scores indicate better results in automated accessibility checks.","example":86,"maximum":100,"minimum":0,"type":"number"},"bestPractices":{"description":"Google Lighthouse Best Practices score on a scale from 0 to 100. Higher scores indicate better adherence to recommended web development practices.","example":86,"maximum":100,"minimum":0,"type":"number"},"performance":{"description":"Google Lighthouse Performance score on a scale from 0 to 100. Higher scores indicate better page performance.","example":86,"maximum":100,"minimum":0,"type":"number"},"seo":{"description":"Google Lighthouse SEO score on a scale from 0 to 100. Higher scores indicate better results in automated search engine optimization checks.","example":86,"maximum":100,"minimum":0,"type":"number"}},"type":"object"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","device","location","scores","lighthouseVersion","audits","reportType"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_23() -> ToolSpec {
    ToolSpec {
            name: "startWebsitePerformanceScan".to_string(),
            description: "Start website performance scan\n\nStart a new website performance scan for the selected website. The scan tests desktop and mobile experiences from multiple geographic regions. Use the returned batch ID to check progress. Performance scans are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Usage limits:** Manual performance scans are limited to one scan per website per hour and five scans per account per hour. Scans initiated through the DreamHost Panel and API share these limits. Scheduled scans do not count toward these limits.\n\n**Required permission:** `website-performance:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/{domain}/performance/scans".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                ],
            content_type: None,
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Start website performance scan".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"batchId":{"format":"uuid","type":"string"},"status":{"description":"Extensible enum. Current scan status.\n\n- `pending` — No test is currently recognized as started or finished.\n- `running` — Scan processing is in progress and one or more tests are still awaiting results.\n- `completed` — All tests produced successful performance reports.\n- `partial_success` — All tests have finished, with both successful and failed results.\n- `failed` — All tests failed without producing a successful performance report.","examples":["pending","running","completed","partial_success","failed"],"type":"string"},"triggeredAt":{"description":"The date and time when the scan was triggered.","format":"date-time","type":"string"}},"required":["batchId","status","triggeredAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_24() -> ToolSpec {
    ToolSpec {
            name: "getWebsitePerformanceScanAvailability".to_string(),
            description: "Get website performance scan availability\n\nCheck whether a new website performance scan can be requested based on both the website-specific and account-wide manual performance scan limits. When either limit applies, `nextAvailableAt` indicates when both restrictions are expected to have expired. Availability can change between this check and a scan request. Performance features are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-performance:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/performance/scans/availability".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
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
                title: Some("Get website performance scan availability".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Availability of a new website performance scan.","properties":{"available":{"description":"Whether a new performance scan can currently be requested, based on website cooldown and account scan limits.","type":"boolean"},"nextAvailableAt":{"description":"Earliest time a new scan is expected to be available when a cooldown or account limit applies. Null when a scan is currently available.","format":"date-time","type":["string","null"]}},"required":["available","nextAvailableAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_25() -> ToolSpec {
    ToolSpec {
            name: "getWebsitePerformanceScanStatus".to_string(),
            description: "Get website performance scan status\n\nGet the progress of a previously requested performance scan. A scan is completed only after every expected device and location test has succeeded and its report is available. Once all tests have reached a result, mixed successful and failed results are marked `partial_success`, and all failed results are marked `failed`. Successfully generated reports remain available in report history. Scan progress is calculated dynamically. Automatic retries may change the reported status and counters. Scan tracking is temporary. An unknown or expired batch ID returns 404, which does not necessarily mean the scan never ran. Performance features are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-performance:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"batchId":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain","batchId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/performance/scans/{batchId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "batchId".to_string(),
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
                title: Some("Get website performance scan status".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Progress of a website performance scan across all requested devices and test locations. Scan progress is calculated dynamically. Automatic retries may change the reported status and counters. The sum of completedScans and failedScans cannot exceed totalScans, and equals totalScans when the reported status is completed, partial_success, or failed.","properties":{"batchId":{"description":"Unique identifier of the scan request.","format":"uuid","type":"string"},"completedScans":{"description":"Number of tests for which a successful performance report is available.","minimum":0,"type":"integer"},"failedScans":{"description":"Number of tests currently considered failed without a successful performance report.","minimum":0,"type":"integer"},"status":{"description":"Extensible enum. Current scan status.\n\n- `pending` — No test is currently recognized as started or finished.\n- `running` — Scan processing is in progress and one or more tests are still awaiting results.\n- `completed` — All tests produced successful performance reports.\n- `partial_success` — All tests have finished, with both successful and failed results.\n- `failed` — All tests failed without producing a successful performance report.","examples":["pending","running","completed","partial_success","failed"],"type":"string"},"totalScans":{"description":"Total number of device and test-location combinations included in the scan. Retry attempts do not increase this value.","minimum":1,"type":"integer"},"triggeredAt":{"description":"The date and time when the scan was triggered.","format":"date-time","type":"string"}},"required":["batchId","status","triggeredAt","totalScans","completedScans","failedScans"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_26() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteVisitorTraffic".to_string(),
            description: "Get website visitor traffic\n\nReturns total request and unique-visitor series for a hosted website. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d","30d"],"type":"string"}},"required":["domain","period"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/visitors".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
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
                title: Some("Get website visitor traffic".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Website visitor traffic metrics, including request counts and unique visitor counts.","properties":{"period":{"enum":["1d","7d","30d"],"type":"string"},"totalRequests":{"properties":{"points":{"items":{"properties":{"count":{"description":"Count for the corresponding time interval.","minimum":0,"type":"integer"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","count"],"type":"object"},"type":"array"},"total":{"description":"Count for the selected period.","minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. For 1d, compares yesterday with the corresponding day one week earlier; for 7d and 30d, compares completed periods. If the previous value is zero and the current value is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["total","points"],"type":"object"},"uniqueVisitors":{"properties":{"points":{"items":{"properties":{"count":{"description":"Count for the corresponding time interval.","minimum":0,"type":"integer"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","count"],"type":"object"},"type":"array"},"total":{"description":"Count for the selected period.","minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. For 1d, compares yesterday with the corresponding day one week earlier; for 7d and 30d, compares completed periods. If the previous value is zero and the current value is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["total","points"],"type":"object"}},"required":["period","totalRequests","uniqueVisitors"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_27() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteBotMetrics".to_string(),
            description: "Get website bot metrics\n\nReturns bot request history, request totals by bot category, and request distributions by bot name. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"}},"required":["domain","period"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/bots".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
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
                title: Some("Get website bot metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Bot request series and named bot distributions; combines two existing downstream analytics queries.","properties":{"categories":{"items":{"properties":{"category":{"description":"Extensible enum. category.","examples":["ai","search_engine","social","others"],"type":"string"},"requests":{"properties":{"points":{"items":{"properties":{"count":{"description":"Count for the corresponding time interval.","minimum":0,"type":"integer"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","count"],"type":"object"},"type":"array"},"total":{"description":"Count for the selected period.","minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. For 1d, compares yesterday with the corresponding day one week earlier; for 7d and 30d, compares completed periods. If the previous value is zero and the current value is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["total","points"],"type":"object"}},"required":["category","requests"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"},"segments":{"items":{"properties":{"bots":{"items":{"properties":{"name":{"example":"Googlebot","type":"string"},"percentage":{"description":"Percentage of requests attributed to this bot within its bot category.","maximum":100,"minimum":0,"type":"number"},"requestCount":{"minimum":0,"type":"integer"}},"required":["name","requestCount","percentage"],"type":"object"},"type":"array"},"category":{"description":"Extensible enum. category.","examples":["ai","search_engine","social","others"],"type":"string"}},"required":["category","bots"],"type":"object"},"type":"array"},"totalRequests":{"properties":{"points":{"items":{"properties":{"count":{"description":"Count for the corresponding time interval.","minimum":0,"type":"integer"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","count"],"type":"object"},"type":"array"},"total":{"description":"Count for the selected period.","minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. For 1d, compares yesterday with the corresponding day one week earlier; for 7d and 30d, compares completed periods. If the previous value is zero and the current value is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["total","points"],"type":"object"}},"required":["period","totalRequests","categories","segments"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_28() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteBrowserMetrics".to_string(),
            description: "Get website browser metrics\n\nReturns visitor request distribution by browser. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"}},"required":["domain","period"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/browsers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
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
                title: Some("Get website browser metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"browsers":{"items":{"properties":{"browser":{"description":"Browser family identified from the visitor user agent. Values are not restricted to a fixed list.","example":"Chrome","type":"string"},"requestCount":{"minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. When the previous period is zero and the current period is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["browser","requestCount"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"}},"required":["period","browsers"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_29() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteDeviceMetrics".to_string(),
            description: "Get website device metrics\n\nReturns visitor request distribution for desktop and mobile devices. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"}},"required":["domain","period"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/devices".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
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
                title: Some("Get website device metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"devices":{"description":"Desktop and mobile buckets, including zero counts.","items":{"properties":{"device":{"description":"Extensible enum. Device classification. Tablet and unknown device classifications are excluded.","examples":["desktop","mobile"],"type":"string"},"requestCount":{"minimum":0,"type":"integer"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. When the previous period is zero and the current period is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"}},"required":["device","requestCount"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"}},"required":["period","devices"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_30() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteLocationMetrics".to_string(),
            description: "Get website location metrics\n\nReturns country and region distributions for visitors or bots. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"},"trafficType":{"description":"Traffic classification.","enum":["visitors","bots"],"type":"string"}},"required":["domain","period","trafficType"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/locations".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "trafficType".to_string(),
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
                title: Some("Get website location metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Country and region totals; city-level data is unavailable.","properties":{"countries":{"description":"Recognized country buckets; unrecognized countries are excluded.","items":{"properties":{"country":{"description":"Country name derived from the visitor location.","example":"Germany","type":"string"},"countryCode":{"description":"Country code reported by website traffic analytics, typically in ISO 3166-1 alpha-2 format.","example":"DE","type":"string"},"region":{"description":"Extensible enum. Geographic region assigned by DreamHost traffic analytics.","examples":["Asia","Europe","North America","South America","Africa","Oceania","Antarctica","Others"],"type":"string"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. When the previous period is zero and the current period is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"},"views":{"minimum":0,"type":"integer"}},"required":["region","country","countryCode","views"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"},"regions":{"description":"All eight region buckets, including zero counts. Unrecognized countries contribute to Others.","items":{"properties":{"region":{"description":"Extensible enum. Geographic region assigned by DreamHost traffic analytics.","examples":["Asia","Europe","North America","South America","Africa","Oceania","Antarctica","Others"],"type":"string"},"views":{"minimum":0,"type":"integer"}},"required":["region","views"],"type":"object"},"type":"array"},"trafficType":{"description":"Extensible enum. Traffic classification.","examples":["visitors","bots"],"type":"string"}},"required":["period","trafficType","countries","regions"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_31() -> ToolSpec {
    ToolSpec {
            name: "getWebsitePageMetrics".to_string(),
            description: "Get website page metrics\n\nReturns popular website pages and historical view counts for each page. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"},"trafficType":{"description":"Traffic classification.","enum":["visitors","bots"],"type":"string"}},"required":["domain","period","trafficType"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/pages".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "trafficType".to_string(),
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
                title: Some("Get website page metrics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Popular website pages and their traffic history.","properties":{"pages":{"items":{"properties":{"page":{"description":"Decoded request path for the website page.","example":"/products","type":"string"},"points":{"items":{"properties":{"timestamp":{"format":"date-time","type":"string"},"views":{"minimum":0,"type":"integer"}},"required":["timestamp","views"],"type":"object"},"type":"array"},"trend":{"description":"Integer percentage change against the comparison period, capped at +1000%. When the previous period is zero and the current period is positive, returns 1000.","example":25,"maximum":1000,"minimum":-100,"type":"integer"},"views":{"minimum":0,"type":"integer"}},"required":["page","views","points"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"},"trafficType":{"description":"Extensible enum. Traffic classification.","examples":["visitors","bots"],"type":"string"}},"required":["period","trafficType","pages"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_32() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteIpStatistics".to_string(),
            description: "Get website IP statistics\n\nReturns visit statistics by IP address for visitor or bot traffic. The response includes individual IP addresses and may contain personal data. Traffic metrics are available only for fully hosted websites, excluding websites hosted on VPS. Traffic metrics are also unavailable when Bunny CDN is active. When Bunny CDN is active, traffic statistics are available through the dedicated CDN metrics endpoint.\n\n**Required permission:** `website-traffic:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"period":{"enum":["1d","7d"],"type":"string"},"trafficType":{"description":"Traffic classification.","enum":["visitors","bots"],"type":"string"}},"required":["domain","period","trafficType"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/traffic/ips".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "period".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "trafficType".to_string(),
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
                title: Some("Get website IP statistics".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"Statistics by IP address for visitor or bot traffic. Pagination is not supported.","properties":{"ips":{"items":{"properties":{"countryCode":{"description":"Two-letter ISO 3166-1 alpha-2 country code. Null when the country code is unavailable or invalid.","example":"US","type":["string","null"]},"ip":{"description":"IP address associated with visitor or bot traffic. May be IPv4 or IPv6.","example":"203.0.113.42","type":"string"},"lastVisited":{"description":"Timestamp of the most recent observed request attributed to this IP address.","format":"date-time","type":"string"},"organization":{"description":"Organization associated with the IP address.","example":"Example Network","type":"string"},"visits":{"description":"Aggregated request count attributed to this IP address by website traffic analytics.","minimum":0,"type":"integer"}},"required":["ip","organization","visits","lastVisited","countryCode"],"type":"object"},"type":"array"},"period":{"enum":["1d","7d"],"type":"string"},"trafficType":{"description":"Extensible enum. Traffic classification.","examples":["visitors","bots"],"type":"string"}},"required":["period","trafficType","ips"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_33() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteAccessLogs".to_string(),
            description: "Get website access logs\n\nReturns up to 200 of the most recent HTTP access log entries matching the specified website, time range, and optional HTTP status code category filters. Logs are retained for up to 7 days, and the requested time range cannot exceed 7 days. Website logs are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-logs:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"from":{"format":"date-time","type":"string"},"statusCodeCategory":{"items":{"enum":[100,200,300,400,500],"type":"integer"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"to":{"format":"date-time","type":"string"}},"required":["domain","from","to"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/logs/access".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "from".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "to".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "statusCodeCategory".to_string(),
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
                title: Some("Get website access logs".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"ip":{"description":"Visitor IP address (IPv4 or IPv6).","example":"203.0.113.42","type":"string"},"path":{"description":"Requested URL path.","type":"string"},"referrer":{"type":["string","null"]},"statusCode":{"maximum":599,"minimum":100,"type":"integer"},"timestamp":{"format":"date-time","type":"string"},"userAgent":{"type":["string","null"]}},"required":["timestamp","ip","path","statusCode","referrer","userAgent"],"type":"object"},"type":"array"}},"required":["data"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_34() -> ToolSpec {
    ToolSpec {
            name: "getWebsiteErrorLogs".to_string(),
            description: "Get website error logs\n\nReturns up to 200 of the most recent error log entries matching the specified website, time range, and optional severity filters. Logs are retained for up to 7 days, and the requested time range cannot exceed 7 days. Website logs are available only for fully hosted websites, excluding websites hosted on VPS.\n\n**Required permission:** `website-logs:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"from":{"format":"date-time","type":"string"},"severity":{"items":{"enum":["critical","warning","error","alert","notice","security"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"to":{"format":"date-time","type":"string"}},"required":["domain","from","to"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}/logs/error".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "from".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "to".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "severity".to_string(),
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
                title: Some("Get website error logs".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"message":{"type":"string"},"severity":{"description":"Extensible enum. WebsiteLogSeverity.","examples":["critical","warning","error","alert","notice","security"],"type":"string"},"timestamp":{"format":"date-time","type":"string"}},"required":["timestamp","severity","message"],"type":"object"},"type":"array"}},"required":["data"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_35() -> ToolSpec {
    ToolSpec {
            name: "createOrConvertParkedWebsite".to_string(),
            description: "Create or convert a parked website\n\nCreates a parked website or converts an existing compatible website to parked. If the website is already parked, the request is rejected.\n\nWhen creating a new website, temporary domains under `dreamhosters.com` and `dream.press` support only a single subdomain label (for example, `example.dreamhosters.com` or `example.dream.press`). Creating nested subdomains under temporary domains is not supported.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/parked".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "domain".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create or convert a parked website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_36() -> ToolSpec {
    ToolSpec {
            name: "createOrConvertDnsOnlyWebsite".to_string(),
            description: "Create or convert a DNS-only website\n\nCreates a DNS-only website or converts an existing compatible website to DNS-only. Existing customer-managed DNS records are preserved. If the website is already configured as DNS-only, the request is rejected.\n\nWhen creating a new website, temporary domains under `dreamhosters.com` and `dream.press` support only a single subdomain label (for example, `example.dreamhosters.com` or `example.dream.press`). Creating nested subdomains under temporary domains is not supported.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/dns-only".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "domain".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create or convert a DNS-only website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_37() -> ToolSpec {
    ToolSpec {
            name: "createOrConvertRedirectWebsite".to_string(),
            description: "Create, convert, or update a redirect website\n\nCreates a redirect website, converts an existing compatible website to redirect, or updates the target of an existing redirect website when the requested target differs. The target must be an absolute HTTP or HTTPS URL. If the website is already configured as a redirect to the same target, the request is rejected.\n\nWhen creating a new website, temporary domains under `dreamhosters.com` and `dream.press` support only a single subdomain label (for example, `example.dreamhosters.com` or `example.dream.press`). Creating nested subdomains under temporary domains is not supported.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"target":{"description":"Absolute HTTP or HTTPS redirect target URL. Redirects use HTTP 301 behavior. Embedded credentials are not supported. The path, query and fragment may only contain letters, digits and `- _ / . ! % = ? & # @ + ~`. The target hostname must differ from the website domain and its www subdomain.","format":"uri","type":"string"}},"required":["domain","target"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/redirect".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "domain".to_string(),
                    "target".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create, convert, or update a redirect website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_38() -> ToolSpec {
    ToolSpec {
            name: "createOrConvertMirrorWebsite".to_string(),
            description: "Create, convert, or update a mirror website\n\nCreates a mirror website, converts an existing compatible website to mirror, or updates the source of an existing mirror website when the requested source differs. The target is a hosted source domain associated with the account. If the website is already configured to mirror the same source, the request is rejected.\n\nWhen creating a new website, temporary domains under `dreamhosters.com` and `dream.press` support only a single subdomain label (for example, `example.dreamhosters.com` or `example.dream.press`). Creating nested subdomains under temporary domains is not supported.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"target":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain","target"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/mirror".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "domain".to_string(),
                    "target".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Create, convert, or update a mirror website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_39() -> ToolSpec {
    ToolSpec {
            name: "createOrConvertHostedWebsite".to_string(),
            description: "Create or convert a hosted website\n\nCreates a hosted website using an eligible hosting service instance, or converts a compatible non-hosted website configuration.\n\nWhen creating a new website, temporary domains under `dreamhosters.com` and `dream.press` support only a single subdomain label (for example, `example.dreamhosters.com` or `example.dream.press`). Creating nested subdomains under temporary domains is not supported.\n\nWhen creating a website with a temporary domain, use `dreamhosters.com` for standard hosting products and `dream.press` for DreamPress.\n\nSupported hosting products: Legacy Shared Hosting (`shared`), Web Hosting (`web_hosting`), Managed VPS (`managed_vps`), Dedicated Server (`dedicated`), and DreamPress (`dreampress`). Legacy DreamPress Basic, Plus, and Pro plans do not support website creation or conversion.\n\nUse [List service instances](#tag/billing-overview/GET/v1/service-instances) in the Billing section to retrieve available service instances and their IDs.\n\nThe `hostingType` value must match the hosting product associated with `serviceInstanceId` and determines which configuration fields are supported. If the selected service instance is not eligible for the requested hosting type or operation, the API returns `409 Conflict` with error code `hosting_not_available`. VPS is managed through server operations and cannot be created through this endpoint. This endpoint does not support changes to the hosting configuration of already hosted websites. To move an eligible hosted website to another hosting server, use the [Switch website server user](#tag/websites-management/PUT/v1/websites/{domain}/server-user) operation.\n\nFor hosting products other than DreamPress, specify an existing server user on the selected server. Use [List server users](#tag/server-users/GET/v1/server-users) to find a user or [Create server user](#tag/server-users/POST/v1/server-users) to create one before submitting this request.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r##"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"body":{"description":"Select a request schema by hostingType. The selected hostingType must match the hosting product of serviceInstanceId.","discriminator":{"mapping":{"dedicated":"#/components/schemas/CreateDedicatedWebsiteRequest","dreampress":"#/components/schemas/CreateDreamPressWebsiteRequest","managed_vps":"#/components/schemas/CreateManagedVpsWebsiteRequest","shared":"#/components/schemas/CreateSharedWebsiteRequest","web_hosting":"#/components/schemas/CreateWebHostingWebsiteRequest"},"propertyName":"hostingType"},"oneOf":[{"additionalProperties":false,"properties":{"documentRoot":{"description":"Document-root path relative to the selected server user's home directory. Defaults to the domain. Use `.` for the server user’s home directory. Trailing slashes are not allowed.","examples":["example.com/public"],"maxLength":128,"minLength":1,"pattern":"^(?!\\/)(?!.*(?:^|\\/)\\.\\.(?:\\/|$))[A-Za-z0-9_.-]+(?:\\/[A-Za-z0-9_.-]+)*$","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"hostingType":{"description":"Hosting product to use for this website.","enum":["shared"],"type":"string"},"phpVersion":{"description":"PHP version to use. It must be one of the available versions returned by [List PHP versions](#tag/server-settings/GET/v1/servers/{server}/php-versions) for the selected server. If omitted, the recommended PHP version for the server is used. If no recommended version is available, specify an available PHP version explicitly.","examples":["8.3"],"pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"server":{"description":"Eligible server within the selected hosting service instance.","examples":["vps61862"],"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["hostingType","domain","serviceInstanceId","serverUserId","server"],"type":"object"},{"additionalProperties":false,"properties":{"documentRoot":{"description":"Document-root path relative to the selected server user's home directory. Defaults to the domain. Use `.` for the server user’s home directory. Trailing slashes are not allowed.","examples":["example.com/public"],"maxLength":128,"minLength":1,"pattern":"^(?!\\/)(?!.*(?:^|\\/)\\.\\.(?:\\/|$))[A-Za-z0-9_.-]+(?:\\/[A-Za-z0-9_.-]+)*$","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"hostingType":{"description":"Hosting product to use for this website.","enum":["web_hosting"],"type":"string"},"phpVersion":{"description":"PHP version to use. It must be one of the available versions returned by [List PHP versions](#tag/server-settings/GET/v1/servers/{server}/php-versions) for the selected server. If omitted, the recommended PHP version for the server is used. If no recommended version is available, specify an available PHP version explicitly.","examples":["8.3"],"pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"server":{"description":"Eligible server within the selected hosting service instance.","examples":["vps61862"],"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["hostingType","domain","serviceInstanceId","serverUserId","server"],"type":"object"},{"additionalProperties":false,"properties":{"documentRoot":{"description":"Document-root path relative to the selected server user's home directory. Defaults to the domain. Use `.` for the server user’s home directory. Trailing slashes are not allowed.","examples":["example.com/public"],"maxLength":128,"minLength":1,"pattern":"^(?!\\/)(?!.*(?:^|\\/)\\.\\.(?:\\/|$))[A-Za-z0-9_.-]+(?:\\/[A-Za-z0-9_.-]+)*$","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"hostingType":{"description":"Hosting product to use for this website.","enum":["managed_vps"],"type":"string"},"phpVersion":{"description":"PHP version to use. It must be one of the available versions returned by [List PHP versions](#tag/server-settings/GET/v1/servers/{server}/php-versions) for the selected server. If omitted, the recommended PHP version for the server is used. If no recommended version is available, specify an available PHP version explicitly.","examples":["8.3"],"pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"server":{"description":"Eligible server within the selected hosting service instance.","examples":["vps61862"],"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["hostingType","domain","serviceInstanceId","serverUserId","server"],"type":"object"},{"additionalProperties":false,"properties":{"documentRoot":{"description":"Document-root path relative to the selected server user's home directory. Defaults to the domain. Use `.` for the server user’s home directory. Trailing slashes are not allowed.","examples":["example.com/public"],"maxLength":128,"minLength":1,"pattern":"^(?!\\/)(?!.*(?:^|\\/)\\.\\.(?:\\/|$))[A-Za-z0-9_.-]+(?:\\/[A-Za-z0-9_.-]+)*$","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"hostingType":{"description":"Hosting product to use for this website.","enum":["dedicated"],"type":"string"},"phpVersion":{"description":"PHP version to use. It must be one of the available versions returned by [List PHP versions](#tag/server-settings/GET/v1/servers/{server}/php-versions) for the selected server. If omitted, the recommended PHP version for the server is used. If no recommended version is available, specify an available PHP version explicitly.","examples":["8.3"],"pattern":"^[0-9]+\\.[0-9]+$","type":"string"},"server":{"description":"Eligible server within the selected hosting service instance.","examples":["vps61862"],"maxLength":32,"minLength":1,"pattern":"^[a-zA-Z0-9._-]+$","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["hostingType","domain","serviceInstanceId","serverUserId","server"],"type":"object"},{"additionalProperties":false,"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"hostingType":{"description":"Hosting product to use for this website.","enum":["dreampress"],"type":"string"},"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["hostingType","domain","serviceInstanceId"],"type":"object"}]}},"required":["body"],"type":"object"}"##)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/websites/hosted".to_string(),
                params: vec![
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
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
                title: Some("Create or convert a hosted website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_40() -> ToolSpec {
    ToolSpec {
            name: "switchWebsiteServerUser".to_string(),
            description: "Switch website server user\n\nChanges the server user assigned to a website. The selected server user must already exist and can be on a different hosting server. Use the `serverUserId` of an existing server user. See [Server Users](#tag/server-users) for managing server users.\n\nSet `moveFiles` to `true` to copy website files and logs to the new user's directory. Original files are preserved, but existing destination files may be overwritten. Set `moveFiles` to `false` to switch users without copying files.\n\nReturns a task to track the operation.\n\n**Required permission:** `websites:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"moveFiles":{"description":"When true, copies website files and logs to the target user, retaining source files. Existing destination files with matching paths may be overwritten. When false, switches the website to the target user without copying files.","examples":[true],"type":"boolean"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["domain","serverUserId","moveFiles"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "PUT".to_string(),
                path_template: "/v1/websites/{domain}/server-user".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "serverUserId".to_string(),
                    "moveFiles".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Switch website server user".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"completedAt":{"description":"The date and time when the task finished, or null if it has not finished.","example":null,"format":"date-time","type":["string","null"]},"createdAt":{"description":"Time when the task record was created. This does not necessarily indicate when execution began.","example":"2026-09-28T10:15:24.000Z","format":"date-time","type":"string"},"status":{"description":"Extensible enum. Current task status.\n\n- `scheduled` — Task is still being processed.\n- `success` — Task completed successfully.\n- `failure` — Task completed with a failure.\n- `died` — Task execution terminated unexpectedly before normal completion.\n- `killed` — A running task was terminated by the system.\n- `canceled` — Task was canceled before execution started.","examples":["scheduled","success","failure","died","killed","canceled"],"type":"string"},"taskId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["taskId","status","createdAt","completedAt"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_41() -> ToolSpec {
    ToolSpec {
            name: "listWebsites".to_string(),
            description: "List websites\n\nReturns websites associated with the authenticated account.\n\n**Required permission:** `websites:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"items":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"hostingType":{"items":{"enum":["shared","web_hosting","managed_vps","dedicated","vps","dreampress"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"},"server":{"items":{"maxLength":32,"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"sort":{"default":"domain:asc","enum":["domain:asc","domain:desc","createdAt:desc","createdAt:asc"],"type":"string"},"type":{"items":{"description":"Website configuration type. `google_hosted` identifies an existing legacy Google Hosted configuration; new Google Hosted websites cannot be created through this API.","enum":["hosted","redirect","mirror","parked","dns_only","google_hosted"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"username":{"items":{"maxLength":32,"minLength":1,"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "server".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "username".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "hostingType".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "type".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "sort".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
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
                title: Some("List websites".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"application":{"properties":{"type":{"description":"Extensible enum. ApplicationType.","examples":["wordpress","remixer"],"type":"string"}},"required":["type"],"type":"object"},"domain":{"allOf":[{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}],"description":"Fully qualified domain name of the website.","examples":["example.com"]},"filesystem":{"dependentRequired":{"serverUserId":["username"],"username":["serverUserId"]},"description":"DreamHost-managed filesystem and access information for the website. The server user ID and username are returned together when available; otherwise both are omitted.","properties":{"documentRoot":{"description":"Document-root path relative to the website server user's home directory.","example":"example.com","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"username":{"description":"Login name of the server user assigned to the website.","example":"myuser","maxLength":32,"minLength":1,"type":"string"}},"required":["documentRoot"],"type":"object"},"hosting":{"properties":{"server":{"description":"Name of the server hosting the website, when applicable.","example":"vps61862","maxLength":32,"minLength":1,"type":"string"},"type":{"description":"Extensible enum. HostingType.","examples":["shared","web_hosting","managed_vps","dedicated","vps","dreampress"],"type":"string"}},"required":["type"],"type":"object"},"runtime":{"description":"Runtime information for the website.","properties":{"phpVersion":{"description":"PHP version currently configured for the website, when applicable.","example":"8.3","pattern":"^[0-9]+\\.[0-9]+$","type":"string"}},"required":["phpVersion"],"type":"object"},"target":{"description":"Effective target URL for redirect and mirror website configurations. It may be absent for legacy or incomplete configurations.","format":"uri","type":"string"},"type":{"description":"Extensible enum. Website configuration type. `google_hosted` identifies an existing legacy Google Hosted configuration; new Google Hosted websites cannot be created through this API.","examples":["hosted","redirect","mirror","parked","dns_only","google_hosted"],"type":"string"}},"required":["domain","type"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_42() -> ToolSpec {
    ToolSpec {
            name: "getWebsite".to_string(),
            description: "Get website\n\nReturns a website by domain name.\n\n**Required permission:** `websites:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"domain":{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}},"required":["domain"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/websites/{domain}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "domain".to_string(),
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
                title: Some("Get website".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"application":{"properties":{"type":{"description":"Extensible enum. ApplicationType.","examples":["wordpress","remixer"],"type":"string"}},"required":["type"],"type":"object"},"domain":{"allOf":[{"description":"Domain names are case-insensitive and may be provided in Unicode or Punycode format. A single trailing dot is allowed. Domain names are normalized to lowercase Punycode without a trailing dot. Multiple trailing dots are not allowed.","examples":["example.com","xn--mnich-kva.com"],"minLength":1,"type":"string"}],"description":"Fully qualified domain name of the website.","examples":["example.com"]},"filesystem":{"dependentRequired":{"serverUserId":["username"],"username":["serverUserId"]},"description":"DreamHost-managed filesystem and access information for the website. The server user ID and username are returned together when available; otherwise both are omitted.","properties":{"documentRoot":{"description":"Document-root path relative to the website server user's home directory.","example":"example.com","type":"string"},"serverUserId":{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"},"username":{"description":"Login name of the server user assigned to the website.","example":"myuser","maxLength":32,"minLength":1,"type":"string"}},"required":["documentRoot"],"type":"object"},"hosting":{"properties":{"server":{"description":"Name of the server hosting the website, when applicable.","example":"vps61862","maxLength":32,"minLength":1,"type":"string"},"type":{"description":"Extensible enum. HostingType.","examples":["shared","web_hosting","managed_vps","dedicated","vps","dreampress"],"type":"string"}},"required":["type"],"type":"object"},"runtime":{"description":"Runtime information for the website.","properties":{"phpVersion":{"description":"PHP version currently configured for the website, when applicable.","example":"8.3","pattern":"^[0-9]+\\.[0-9]+$","type":"string"}},"required":["phpVersion"],"type":"object"},"target":{"description":"Effective target URL for redirect and mirror website configurations. It may be absent for legacy or incomplete configurations.","format":"uri","type":"string"},"type":{"description":"Extensible enum. Website configuration type. `google_hosted` identifies an existing legacy Google Hosted configuration; new Google Hosted websites cannot be created through this API.","examples":["hosted","redirect","mirror","parked","dns_only","google_hosted"],"type":"string"}},"required":["domain","type"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_43() -> ToolSpec {
    ToolSpec {
            name: "listServiceInstances".to_string(),
            description: "List service instances\n\nLists active DreamHost services and their plan details associated with your account.\n\n**Required permission:** `billing:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"},"planId":{"items":{"pattern":"^[0-9]+$","type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"productType":{"items":{"description":"Type of purchased product supported by this API. Additional product types may be supported in the future.","enum":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"examples":["managed_vps"],"type":"string"},"minItems":1,"type":"array","uniqueItems":true,"x-mcp-query-explode":false},"sort":{"default":"startedAt:desc","enum":["startedAt:desc","startedAt:asc","id:asc","id:desc"],"type":"string"}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/service-instances".to_string(),
                params: vec![
                    ParamBinding {
                        name: "sort".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "productType".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "planId".to_string(),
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
                title: Some("List service instances".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"description":"A purchased DreamHost service associated with your account.","properties":{"chargedThrough":{"description":"Date through which the service has been charged, when available. This is not necessarily the next renewal date.","format":"date","type":["string","null"]},"id":{"allOf":[{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}],"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"]},"plan":{"properties":{"billingInterval":{"description":"Standard calendar billing interval for this plan in ISO 8601 duration notation, when available. A service instance may have a different effective billing interval.","examples":["P1M"],"pattern":"^P(?:[1-9][0-9]*M|[1-9][0-9]*Y)$","type":["string","null"]},"id":{"description":"Identifier of the purchased plan.","examples":["1401"],"pattern":"^[0-9]+$","type":"string"},"name":{"description":"Plan name, when available.","examples":["VPS Basic"],"type":["string","null"]},"productType":{"description":"Extensible enum. Type of purchased product supported by this API. Additional product types may be supported in the future.","examples":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"type":"string"}},"required":["id","name","productType","billingInterval"],"type":"object"},"startedAt":{"description":"Service start date, when available.","format":"date","type":["string","null"]},"status":{"description":"Service instance status. Only active service instances are returned.","enum":["active"],"type":"string"}},"required":["id","status","startedAt","chargedThrough","plan"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_44() -> ToolSpec {
    ToolSpec {
            name: "getServiceInstance".to_string(),
            description: "Get service instance\n\nReturns details of an active DreamHost service associated with your account.\n\n**Required permission:** `billing:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"serviceInstanceId":{"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"],"pattern":"^[1-9][0-9]{0,18}$","type":"string"}},"required":["serviceInstanceId"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/service-instances/{serviceInstanceId}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "serviceInstanceId".to_string(),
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
                title: Some("Get service instance".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"description":"A purchased DreamHost service associated with your account.","properties":{"chargedThrough":{"description":"Date through which the service has been charged, when available. This is not necessarily the next renewal date.","format":"date","type":["string","null"]},"id":{"allOf":[{"description":"Positive decimal identifier represented as a string without leading zeros. Maximum supported value: 9223372036854775807.","pattern":"^[1-9][0-9]{0,18}$","type":"string"}],"description":"Unique identifier of a service instance, represented as a string to preserve integer precision.","examples":["61862"]},"plan":{"properties":{"billingInterval":{"description":"Standard calendar billing interval for this plan in ISO 8601 duration notation, when available. A service instance may have a different effective billing interval.","examples":["P1M"],"pattern":"^P(?:[1-9][0-9]*M|[1-9][0-9]*Y)$","type":["string","null"]},"id":{"description":"Identifier of the purchased plan.","examples":["1401"],"pattern":"^[0-9]+$","type":"string"},"name":{"description":"Plan name, when available.","examples":["VPS Basic"],"type":["string","null"]},"productType":{"description":"Extensible enum. Type of purchased product supported by this API. Additional product types may be supported in the future.","examples":["shared","web_hosting","managed_vps","vps","managed_vsql","dedicated","dreampress"],"type":"string"}},"required":["id","name","productType","billingInterval"],"type":"object"},"startedAt":{"description":"Service start date, when available.","format":"date","type":["string","null"]},"status":{"description":"Service instance status. Only active service instances are returned.","enum":["active"],"type":"string"}},"required":["id","status","startedAt","chargedThrough","plan"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_45() -> ToolSpec {
    ToolSpec {
            name: "listAnnouncementLists".to_string(),
            description: "List announcement lists\n\nLists existing announcement lists accessible to your account.\n\n**Required permission:** `announcement-lists:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"}},"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/announcement-lists".to_string(),
                params: vec![
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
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
                title: Some("List announcement lists".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"address":{"example":"news@example.com","format":"email","type":"string"},"createdAt":{"description":"Date when the announcement list was created. Null if unavailable.","example":"2020-01-01","format":"date","type":["string","null"]},"maximumBounces":{"description":"Configured maximum number of bounces before a subscriber is automatically removed.","example":5,"type":"integer"},"name":{"description":"Name of the announcement list. An empty string is returned if no name is available.","example":"Example News","type":"string"},"subscriberCount":{"description":"Number of subscribers in the announcement list, excluding those pending confirmation.","example":1,"minimum":0,"type":"integer"}},"required":["address","name","createdAt","maximumBounces","subscriberCount"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_46() -> ToolSpec {
    ToolSpec {
            name: "listAnnouncementListSubscribers".to_string(),
            description: "List announcement list subscribers\n\nLists confirmed subscribers and pending subscription invitations for an existing announcement list.\n\n**Required permission:** `announcement-lists:read`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"address":{"format":"email","maxLength":161,"type":"string"},"limit":{"default":50,"maximum":100,"minimum":1,"type":"integer"},"offset":{"default":0,"minimum":0,"type":"integer"}},"required":["address"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/v1/announcement-lists/{address}/subscribers".to_string(),
                params: vec![
                    ParamBinding {
                        name: "address".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "limit".to_string(),
                        location: ParamLocation::Query,
                    },
                    ParamBinding {
                        name: "offset".to_string(),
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
                title: Some("List announcement list subscribers".to_string()),
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"data":{"items":{"properties":{"bounceCount":{"description":"Current bounce count for the subscriber. Null if the subscriber is pending confirmation.","minimum":0,"type":["integer","null"]},"email":{"example":"reader@example.net","format":"email","type":"string"},"name":{"description":"Subscriber's name. Null if no name is available.","example":"Reader","type":["string","null"]},"status":{"description":"Extensible enum. Subscription status: subscribed or pending confirmation.","examples":["subscribed","pending_confirmation"],"type":"string"},"subscribedAt":{"description":"Date and time when the subscriber joined the announcement list. Null if unavailable or if the subscriber is pending confirmation.","format":"date-time","type":["string","null"]}},"required":["email","name","status","subscribedAt","bounceCount"],"type":"object"},"type":"array"},"meta":{"properties":{"limit":{"description":"Maximum number of items requested for this page.","examples":[20],"maximum":100,"minimum":1,"type":"integer"},"offset":{"description":"Number of items skipped before the first item in this page.","examples":[0],"minimum":0,"type":"integer"},"total":{"description":"Total number of items matching the request, before pagination is applied.","examples":[125],"minimum":0,"type":"integer"}},"required":["limit","offset","total"],"type":"object"}},"required":["data","meta"],"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_47() -> ToolSpec {
    ToolSpec {
            name: "inviteAnnouncementListSubscriber".to_string(),
            description: "Invite announcement list subscriber\n\nQueues an opt-in invitation to join the announcement list. The recipient becomes a subscriber after confirming the invitation. Another invitation cannot be queued if the recipient is already subscribed, an invitation is already queued, or a confirmation request was created for the same recipient and list within the previous two days.\n\n**Rate limits:** By default, 100 requests per hour and 500 requests per 24 hours per account, across all announcement lists.\n\n**Required permission:** `announcement-lists:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"address":{"format":"email","maxLength":161,"type":"string"},"email":{"description":"ASCII subscriber email address, normalized to lowercase after trimming. Use Punycode for internationalized domains.","example":"new-reader@example.net","format":"email","maxLength":64,"pattern":"^(?!.*\\.\\.)[A-Za-z0-9_+&-](?:[A-Za-z0-9_+&.-]*[A-Za-z0-9_+&-])?@[^@]+$","type":"string"},"name":{"description":"Optional subscriber name. Leading and trailing whitespace is removed. Maximum 64 UTF-8 bytes. Empty names are treated as omitted. Control characters and whitespace other than ordinary spaces are not allowed.","example":"Reader","maxLength":64,"type":"string"},"notifyWhenComplete":{"default":false,"description":"Whether to notify the Announcement List address after the invited subscriber confirms their subscription. This does not affect sending the subscription confirmation email.","type":"boolean"}},"required":["address","email"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/announcement-lists/{address}/subscriber-invitations".to_string(),
                params: vec![
                    ParamBinding {
                        name: "address".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "email".to_string(),
                    "name".to_string(),
                    "notifyWhenComplete".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Invite announcement list subscriber".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
fn build_operation_48() -> ToolSpec {
    ToolSpec {
            name: "removeAnnouncementListSubscriber".to_string(),
            description: "Remove announcement list subscriber\n\nRemoves a subscriber from an existing announcement list.\n\n**Rate limits:** By default, 500 requests per 24 hours per account, across all announcement lists.\n\n**Required permission:** `announcement-lists:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"address":{"format":"email","maxLength":161,"type":"string"},"email":{"format":"email","maxLength":64,"type":"string"}},"required":["address","email"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "DELETE".to_string(),
                path_template: "/v1/announcement-lists/{address}/subscribers/{email}".to_string(),
                params: vec![
                    ParamBinding {
                        name: "address".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "email".to_string(),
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
                title: Some("Remove announcement list subscriber".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_49() -> ToolSpec {
    ToolSpec {
            name: "postAnnouncement".to_string(),
            description: "Post announcement\n\nQueues an announcement for delivery to an existing announcement list. Delivery may be scheduled.\n\n**Rate limits:** By default, 50 requests per hour and 250 requests per 24 hours per account, across all announcement lists.\n\n**Required permission:** `announcement-lists:write`.".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"Idempotency-Key":{"format":"uuid","type":"string"},"address":{"format":"email","maxLength":161,"type":"string"},"allowDuplicate":{"default":false,"description":"Allow reposting duplicate content. Duplicate detection compares the message body against queued and archived announcements for the same list, without a time window. Subject, type, charset and scheduled time are ignored. This does not bypass Idempotency-Key behavior.","type":"boolean"},"charset":{"description":"Character encoding of the announcement content, named in the Content-Type of the mail. Defaults to the character set of the list. The message is sent as given, without conversion.","example":"UTF-8","maxLength":32,"type":"string"},"message":{"description":"Announcement content. Empty or whitespace-only messages are not accepted. Meaningful whitespace and line breaks are preserved. HTML content is not sanitized.","example":"Hello subscribers!","minLength":1,"pattern":"\\S","type":"string"},"scheduledAt":{"description":"Earliest eligible delivery time. Include a timezone offset or Z. If omitted or in the past, the announcement becomes eligible for delivery as soon as possible. Actual delivery time may vary; fractional-second precision is not guaranteed.","example":"2026-11-15T10:30:00Z","format":"date-time","type":"string"},"subject":{"description":"Optional subject, up to 128 UTF-8 bytes. Leading and trailing whitespace is removed. Empty or omitted values use the list default subject. ASCII control characters are not allowed.","example":"Monthly news","maxLength":128,"pattern":"^[^\\x00-\\x1F\\x7F]*$","type":"string"},"type":{"default":"text","enum":["text","html"],"type":"string"}},"required":["address","message"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::Rest(RestOperation {
                method: "POST".to_string(),
                path_template: "/v1/announcement-lists/{address}/announcements".to_string(),
                params: vec![
                    ParamBinding {
                        name: "address".to_string(),
                        location: ParamLocation::Path,
                    },
                    ParamBinding {
                        name: "Idempotency-Key".to_string(),
                        location: ParamLocation::Header,
                    },
                ],
                body_fields: vec![
                    "message".to_string(),
                    "subject".to_string(),
                    "type".to_string(),
                    "scheduledAt".to_string(),
                    "charset".to_string(),
                    "allowDuplicate".to_string(),
                ],
            content_type: Some("application/json".to_string()),
            raw_body: false,
            media: None,
        }),
            hints: ToolHints {
                title: Some("Post announcement".to_string()),
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}

/// Profiles exposed when neither config.toml nor MCP_FACTORY_PROFILES choose.
#[rustfmt::skip]
pub fn default_profiles() -> Vec<String> {
    vec!["read".to_string(), "write".to_string()]
}

/// Tool name -> runtime profiles (see `--tool-config`).
#[rustfmt::skip]
pub fn build_tool_profiles() -> Vec<(&'static str, &'static [&'static str])> {
    vec![
        ("changeServerUserPassword", &["write"]),
        ("createDnsRecords", &["write"]),
        ("createOrConvertDnsOnlyWebsite", &["write"]),
        ("createOrConvertHostedWebsite", &["write"]),
        ("createOrConvertMirrorWebsite", &["write"]),
        ("createOrConvertParkedWebsite", &["write"]),
        ("createOrConvertRedirectWebsite", &["write"]),
        ("createServerUser", &["write"]),
        ("deleteDnsRecord", &["write"]),
        ("deleteServerUser", &["write"]),
        ("getCurrentApiIdentity", &["read"]),
        ("getServer", &["read"]),
        ("getServerMetrics", &["read"]),
        ("getServerUser", &["read"]),
        ("getServiceInstance", &["read"]),
        ("getTask", &["read"]),
        ("getWebsite", &["read"]),
        ("getWebsiteAccessLogs", &["read"]),
        ("getWebsiteBotMetrics", &["read"]),
        ("getWebsiteBrowserMetrics", &["read"]),
        ("getWebsiteDeviceMetrics", &["read"]),
        ("getWebsiteErrorLogs", &["read"]),
        ("getWebsiteIpStatistics", &["read"]),
        ("getWebsiteLocationMetrics", &["read"]),
        ("getWebsitePageMetrics", &["read"]),
        ("getWebsitePerformanceOverview", &["read"]),
        ("getWebsitePerformanceReport", &["read"]),
        ("getWebsitePerformanceScanAvailability", &["read"]),
        ("getWebsitePerformanceScanStatus", &["read"]),
        ("getWebsiteVisitorTraffic", &["read"]),
        ("inviteAnnouncementListSubscriber", &["write"]),
        ("listAnnouncementLists", &["read"]),
        ("listAnnouncementListSubscribers", &["read"]),
        ("listDnsRecords", &["read"]),
        ("listServerPhpVersions", &["read"]),
        ("listServers", &["read"]),
        ("listServerUsers", &["read"]),
        ("listServiceInstances", &["read"]),
        ("listWebsitePerformanceReports", &["read"]),
        ("listWebsites", &["read"]),
        ("postAnnouncement", &["write"]),
        ("powerCycleServer", &["write"]),
        ("reloadServerHttpService", &["write"]),
        ("removeAnnouncementListSubscriber", &["write"]),
        ("restartServer", &["write"]),
        ("startWebsitePerformanceScan", &["write"]),
        ("switchWebsiteServerUser", &["write"]),
        ("updateDnsRecord", &["write"]),
        ("updateServer", &["write"]),
        ("updateServerUser", &["write"]),
    ]
}
