//! Pattern: Test Double - code that must be REFUSED. Nothing here runs: each `expect` is fulfilled only while
//! `clippy.toml` bans that item; otherwise `unfulfilled_lint_expectations` is an error in the clippy gate.

#![allow(dead_code, reason = "compiled for the lint only")]

use atspi_proxies::accessible::{AccessibleProxy, ObjectRefExt};
use atspi_proxies::component::ComponentProxy;
use atspi_proxies::proxy_ext::ProxyExt;
use zbus::fdo::DBusProxy;
use zbus::zvariant::Value;

#[expect(clippy::disallowed_types, reason = "can set any property")]
fn properties(_: &zbus::fdo::PropertiesProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "sees every message")]
fn monitoring(_: &zbus::fdo::MonitoringProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "reads all properties")]
fn objects(_: &zbus::fdo::ObjectManagerProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "not needed")]
fn stats(_: &zbus::fdo::StatsProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "not needed")]
fn introspectable(_: &zbus::fdo::IntrospectableProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "not needed")]
fn peer(_: &zbus::fdo::PeerProxy<'_>) {}
#[expect(clippy::disallowed_types, reason = "serves objects")]
fn server(_: &zbus::ObjectServer) {}

async fn connection(c: &zbus::Connection) {
    #[expect(clippy::disallowed_methods, reason = "takes a name on the bus")]
    let _ = c.request_name("org.a11y.atspi.Registry").await;
    #[expect(clippy::disallowed_methods, reason = "takes a name on the bus")]
    let _ = c
        .request_name_with_flags("a.b", zbus::fdo::RequestNameFlags::ReplaceExisting.into())
        .await;
    #[expect(clippy::disallowed_methods, reason = "changes names on the bus")]
    let _ = c.release_name("a.b").await;
    #[expect(clippy::disallowed_methods, reason = "serves objects")]
    let _ = c.object_server();
    #[expect(clippy::disallowed_methods, reason = "sends")]
    let _ = zbus::Connection::reply::<()>;
    #[expect(clippy::disallowed_methods, reason = "builds a call by hand")]
    let _ = zbus::Message::method_call("/", "Set");
    #[expect(clippy::disallowed_methods, reason = "another bus than the token's")]
    let _ = zbus::connection::Builder::session();
    #[expect(clippy::disallowed_methods, reason = "another bus than the token's")]
    let _ = zbus::connection::Builder::system();
}

async fn proxies(
    c: &zbus::Connection,
    a: &AccessibleProxy<'_>,
    p: &ComponentProxy<'_>,
    d: &DBusProxy<'_>,
) {
    #[expect(
        clippy::disallowed_methods,
        reason = "default cache fetches all properties"
    )]
    let _ = AccessibleProxy::new(c).await;
    #[expect(
        clippy::disallowed_methods,
        reason = "default cache fetches all properties"
    )]
    let _ = ComponentProxy::new(c).await;
    #[expect(
        clippy::disallowed_methods,
        reason = "default cache fetches all properties"
    )]
    let _ = DBusProxy::new(c).await;
    #[expect(
        clippy::disallowed_methods,
        reason = "the untyped proxy can call anything"
    )]
    let _ = a.inner();
    #[expect(
        clippy::disallowed_methods,
        reason = "the untyped proxy can call anything"
    )]
    let _ = p.inner();
    #[expect(
        clippy::disallowed_methods,
        reason = "the untyped proxy can call anything"
    )]
    let _ = d.inner();
    #[expect(clippy::disallowed_methods, reason = "reads a description")]
    let _ = a.receive_description_changed().await;
    #[expect(clippy::disallowed_methods, reason = "reads a help text")]
    let _ = a.cached_help_text();
    #[expect(clippy::disallowed_methods, reason = "reads other processes")]
    let _ = d.list_names().await;
    #[expect(clippy::disallowed_methods, reason = "another way to a proxy")]
    let _ = a.proxies().await;
    let reference = atspi_common::ObjectRefOwned::default();
    #[expect(clippy::disallowed_methods, reason = "another way to a proxy")]
    let _ = reference.as_accessible_proxy(c).await;
}

/// The untyped proxy that `AsRef` still hands out: its calls are refused one by one.
async fn untyped(a: &AccessibleProxy<'_>) {
    let raw = a.as_ref();
    #[expect(clippy::disallowed_methods, reason = "writes a property")]
    let _ = raw.set_property("CurrentValue", Value::from(42.0)).await;
    #[expect(clippy::disallowed_methods, reason = "calls anything")]
    let _ = raw.call_method("DoIt", &()).await;
    #[expect(clippy::disallowed_methods, reason = "reads anything")]
    let _ = raw.introspect().await;
}
