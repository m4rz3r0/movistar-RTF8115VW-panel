//! Pruebas internas del saneado de las fixtures.

use super::*;

#[test]
fn sensitive_names() {
    for (t, v) in [
        ("key_phrase", "x"),
        ("acs_password", "x"),
        ("GponSerialNumber", "x"),
        ("wps_device_pin", "55556666"),
        ("directory_number", "555"),
        ("register_uri", "555"),
        ("connectionRequestURL", "x"),
        ("UserName", "x"),
        ("dhcpv4_opt", "0c 01"),
        ("pri_svr_secret", "x"),
        ("wifi_passphrase", "x"),
        ("admin_pwd", "x"),
        ("api_token", "x"),
        ("contact_email", "x"),
        ("Description", "x"),
        ("user_agent_domain", "x"),
        ("wifi_ssid_id", "Casa"),
        ("wep_key1_type", "abc"),
    ] {
        assert!(is_sensitive(t, v), "{t}");
    }
    for (t, v) in [
        ("nat_port_mapping_id", "3"),
        ("wifi_ssid_id", "1"),
        ("ssid_hide", "0"),
        ("regen_key_interval", "3600"),
        ("wep_key1_type", "-1"),
        ("bssid", "aa:bb:cc:00:11:22"),
        ("igmp_snooping", "1"),
        ("RevisionNumber", "7"),
        ("authentication", "4"),
        ("dhcpv4_opt60", "0"),
        ("name", "ip2"),
    ] {
        assert!(!is_sensitive(t, v), "{t}");
    }
}

#[test]
fn sanitizes_consistently() {
    let mut s = Sanitizer::new();
    let a = s
        .sanitize(
            "<R><ssid>Casa</ssid><key_phrase>secreta1</key_phrase><mac_addr>AA:BB:CC:00:11:22</mac_addr>\
             <ipaddr>9.9.9.9</ipaddr><gw_addr>192.168.1.60</gw_addr><pre_shared_key></pre_shared_key><desc>LAN</desc></R>",
        )
        .unwrap();
    assert_eq!(
        a,
        "<R><ssid>RED-1</ssid><key_phrase>X-REDACTED-X</key_phrase><mac_addr>02:00:00:00:00:01</mac_addr>\
         <ipaddr>203.0.113.1</ipaddr><gw_addr>192.168.1.60</gw_addr><pre_shared_key></pre_shared_key><desc>LAN</desc></R>"
    );
    let b = s
        .sanitize(
            "<R><bssid>aa:bb:cc:00:11:22</bssid><acs_URL>http://9.9.9.9:7547/</acs_URL>\
             <ntp_svr_1>http://9.9.9.9:7547/</ntp_svr_1><desc>nas</desc><HostName>pc</HostName></R>",
        )
        .unwrap();
    assert_eq!(
        b,
        "<R><bssid>02:00:00:00:00:01</bssid><acs_URL>X-REDACTED-X</acs_URL>\
         <ntp_svr_1>http://203.0.113.1:7547/</ntp_svr_1><desc>desc-1</desc><HostName>host-1</HostName></R>"
    );
    let removed: Vec<_> = s.removed_values().collect();
    assert!(removed.contains(&"secreta1") && removed.contains(&"9.9.9.9"));
}

#[test]
fn mac_forms_and_global_ipv6() {
    let mut s = Sanitizer::new();
    let out = s
        .sanitize(
            "<R><hwaddr>AA-BB-CC-00-11-22</hwaddr><mac_addr>aabbcc001122</mac_addr>\
             <rx_byte>987654321098</rx_byte><ipv6_addr>2620:fe::fe</ipv6_addr>\
             <ss_ipv6_prefix>fd00::</ss_ipv6_prefix><dst_addr>2620:fe::fe/64</dst_addr></R>",
        )
        .unwrap();
    assert_eq!(
        out,
        "<R><hwaddr>02-00-00-00-00-01</hwaddr><mac_addr>020000000001</mac_addr>\
         <rx_byte>987654321098</rx_byte><ipv6_addr>2001:db8::1</ipv6_addr>\
         <ss_ipv6_prefix>fd00::</ss_ipv6_prefix><dst_addr>2001:db8::1/64</dst_addr></R>"
    );
}

#[test]
fn unknown_tags_and_sensitive_names_fail() {
    let mut s = Sanitizer::new();
    let e = s
        .sanitize("<R><nuevo_campo></nuevo_campo></R>")
        .unwrap_err();
    assert!(e.contains("nuevo_campo"), "{e}");
    assert!(s.check_file_name("cbGetX__dmz=1_all=ALL").is_ok());
    assert!(s.check_file_name("cbGetX__raro=1").is_err());
    assert!(s.check_file_name("cbGetX__ssid=Casa").is_err());
}

#[test]
fn learned_values_are_scrubbed_inside_other_values() {
    let mut s = Sanitizer::new();
    let status =
        "<R><wps_status_string>WPS en Casa-Pepe y operadora1.example</wps_status_string></R>";
    let ap = "<R><ssid>Casa-Pepe</ssid><UserName>operadora1</UserName></R>";
    s.learn(status);
    s.learn(ap);
    assert_eq!(
        s.sanitize(status).unwrap(),
        "<R><wps_status_string>WPS en RED-1 y X-REDACTED-X.example</wps_status_string></R>"
    );
    assert_eq!(
        s.sanitize(ap).unwrap(),
        "<R><ssid>RED-1</ssid><UserName>X-REDACTED-X</UserName></R>"
    );
    let removed: Vec<_> = s.removed_values().collect();
    assert_eq!(removed, ["Casa-Pepe", "operadora1"]);
}

#[test]
fn operador_a_10_255() {
    let mut n = Neutralizador::new();
    let out = n
        .neutralizar(
            "cbGetWanIPIntf.xml",
            "<R><ip>10.255.0.200</ip><gw>192.168.144.1</gw><r>172.16.0.1</r>\
             <c>100.64.0.1</c><ip2>10.255.0.200</ip2><m>255.255.224.0</m></R>",
        )
        .unwrap();
    assert_eq!(
        out,
        "<R><ip>10.255.0.1</ip><gw>192.168.144.1</gw><r>10.255.0.2</r>\
         <c>10.255.0.3</c><ip2>10.255.0.1</ip2><m>255.255.224.0</m></R>"
    );
}
