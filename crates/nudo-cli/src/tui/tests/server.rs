use super::*;

#[test]
fn server_label_shortens_host_names() {
    assert_eq!(server_label("http://host.example.ts.net:7878"), "host:7878");
    assert_eq!(server_label("http://host"), "host");
    assert_eq!(server_label("https://host.example/api"), "host");
    assert_eq!(server_label("host:7878"), "host:7878");
    assert_eq!(server_label("http://user:pw@host:7878"), "host:7878");
}

#[test]
fn server_label_shows_loopback_as_local() {
    for server in [
        "http://127.0.0.1:7878",
        "http://localhost:7878",
        "http://[::1]:7878",
        "http://[::1]",
    ] {
        assert_eq!(server_label(server), "local", "{server}");
    }
}

#[test]
fn server_label_keeps_ip_addresses_whole() {
    assert_eq!(
        server_label("http://192.168.1.10:7878"),
        "192.168.1.10:7878"
    );
    assert_eq!(server_label("http://192.168.1.10"), "192.168.1.10");
    assert_eq!(
        server_label("http://[2001:db8::1]:7878"),
        "[2001:db8::1]:7878"
    );
    assert_eq!(server_label("http://[2001:db8::1]"), "[2001:db8::1]");
}
