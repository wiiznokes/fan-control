//! Code copied from libcosmic's commit 56750c7695 (#1527) and adapted to fan-control:
//! the pinned libcosmic (3e78eb2) builds an invalid object path from an app ID with a
//! hyphen, and exits when it fails to serve it. Can be replaced by
//! `cosmic::app::run_single_instance` once libcosmic is updated.

use std::{any::TypeId, collections::HashMap};

use common::APP_ID;
use cosmic::{
    dbus_activation::{DbusActivation, DbusActivationInterfaceProxy},
    iced::{
        Subscription,
        futures::{SinkExt, StreamExt},
        stream,
    },
};

use crate::message::AppMsg;

pub fn subscription() -> Subscription<AppMsg> {
    Subscription::run_with_id(
        TypeId::of::<DbusActivation>(),
        stream::channel(10, move |mut output| async move {
            let mut single_instance: DbusActivation = DbusActivation::new();
            let mut rx = single_instance.rx();
            if let Ok(_conn) = serve(APP_ID, single_instance)
                .await
                .inspect_err(|err| error!("Failed to serve dbus: {err}"))
            {
                while let Some(msg) = rx.next().await {
                    if let Err(err) = output.send(AppMsg::DbusActivation(msg)).await {
                        error!("Failed to send message: {err}");
                    }
                }
            }

            loop {
                cosmic::iced::futures::pending!();
            }
        }),
    )
}

fn object_path(app_id: &str) -> String {
    format!("/{}", app_id.replace('.', "/").replace('-', "_"))
}

async fn serve(app_id: &str, single_instance: DbusActivation) -> zbus::Result<zbus::Connection> {
    let conn = zbus::connection::Builder::session()?.build().await?;
    let path = object_path(app_id);
    // XXX Setup done this way seems to be more reliable.
    //
    // the docs for serve_at seem to imply it will replace the
    // existing interface at the requested path, but it doesn't
    // seem to work that way all the time. The docs for
    // object_server().at() imply it won't replace the existing
    // interface.
    //
    // request_name is used either way, with the builder or
    // with the connection, but it must be done after the
    // object server is setup.
    if !conn
        .object_server()
        .at(path.as_str(), single_instance)
        .await?
    {
        return Err(zbus::fdo::Error::ObjectPathInUse(path).into());
    }
    conn.request_name(app_id).await?;
    Ok(conn)
}

pub fn activate_running_instance() {
    let activation_token = std::env::var("XDG_ACTIVATION_TOKEN").ok();

    let path = object_path(APP_ID);

    let res = zbus::block_on(async {
        let conn = zbus::Connection::session().await?;

        let builder = DbusActivationInterfaceProxy::builder(&conn)
            .destination(APP_ID)?
            .path(path)?;
        let mut proxy = builder.build().await?;

        let mut platform_data = HashMap::new();
        if let Some(activation_token) = activation_token {
            platform_data.insert("activation-token", activation_token.into());
        }
        if let Ok(startup_id) = std::env::var("DESKTOP_STARTUP_ID") {
            platform_data.insert("desktop-startup-id", startup_id.into());
        }

        proxy.activate(platform_data).await
    });

    match res {
        Ok(()) => info!("Successfully activated another instance"),
        Err(err) => warn!("Failed to activate another instance: {err}"),
    }
}
