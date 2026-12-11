//! The screen module's Bluetooth connection.
use crate::{
    ble_frame::{Frame, decode},
    dial::{Error, Link},
};
use btleplug::{
    api::{Central, Characteristic, Manager as _, Peripheral as _, ScanFilter, ValueNotification, WriteType},
    platform::{Adapter, Manager, Peripheral},
};
use futures::{Stream, StreamExt};
use std::{pin::Pin, time::Duration};
use tokio::time::{sleep, timeout};
use uuid::{Uuid, uuid};

const SERVICE: Uuid = uuid!("1f40eaf8-aab4-14a3-f1ba-f61f35cddbaa");
const COMMAND: Uuid = uuid!("1f400001-aab4-14a3-f1ba-f61f35cddbaa");
const REPLY: Uuid = uuid!("1f400002-aab4-14a3-f1ba-f61f35cddbaa");
const BULK: Uuid = uuid!("1f400003-aab4-14a3-f1ba-f61f35cddbaa");
const BULK_REPLY: Uuid = uuid!("1f400004-aab4-14a3-f1ba-f61f35cddbaa");
const NAME: &str = "Zoom75 Screen";
const SEARCH: Duration = Duration::from_secs(20);

pub struct Screen {
    device: Peripheral,
    command: Characteristic,
    bulk: Characteristic,
    replies: Pin<Box<dyn Stream<Item = ValueNotification> + Send>>,
}

impl From<btleplug::Error> for Error {
    fn from(e: btleplug::Error) -> Self {
        Error::Link(e.to_string())
    }
}

async fn search(adapter: &Adapter) -> Result<Peripheral, Error> {
    loop {
        for p in adapter.peripherals().await? {
            let Some(info) = p.properties().await? else { continue };
            if info.services.contains(&SERVICE) || info.local_name.as_deref() == Some(NAME) {
                return Ok(p);
            }
        }
        sleep(Duration::from_millis(300)).await;
    }
}

impl Screen {
    pub async fn connect() -> Result<Self, Error> {
        let adapter = Manager::new().await?.adapters().await?.into_iter().next().ok_or(Error::NotFound)?;
        adapter.start_scan(ScanFilter::default()).await?;
        let found = timeout(SEARCH, search(&adapter)).await;
        let _ = adapter.stop_scan().await;
        let device = found.map_err(|_| Error::NotFound)??;
        device.connect().await?;
        match Self::open(device.clone()).await {
            Ok(s) => Ok(s),
            Err(e) => {
                // A link left open stops the screen from being found again.
                let _ = device.disconnect().await;
                Err(e)
            }
        }
    }

    async fn open(device: Peripheral) -> Result<Self, Error> {
        device.discover_services().await?;
        let all = device.characteristics();
        let pick = |id: Uuid| all.iter().find(|c| c.uuid == id).cloned().ok_or(Error::NotFound);
        device.subscribe(&pick(REPLY)?).await?;
        device.subscribe(&pick(BULK_REPLY)?).await?;
        let replies = device.notifications().await?;
        sleep(Duration::from_millis(400)).await;
        Ok(Self { command: pick(COMMAND)?, bulk: pick(BULK)?, replies, device })
    }

    pub async fn close(self) {
        let _ = self.device.disconnect().await;
    }
}

impl Link for Screen {
    async fn command(&mut self, data: &[u8]) -> Result<(), Error> {
        Ok(self.device.write(&self.command, data, WriteType::WithResponse).await?)
    }

    /// Waits for each packet: the screen loses unacknowledged ones and shows a torn picture.
    async fn bulk(&mut self, data: &[u8]) -> Result<(), Error> {
        Ok(self.device.write(&self.bulk, data, WriteType::WithResponse).await?)
    }

    async fn reply(&mut self, within: Duration) -> Result<Option<Frame>, Error> {
        loop {
            match timeout(within, self.replies.next()).await {
                Ok(Some(n)) => {
                    if let Some(f) = decode(&n.value) {
                        return Ok(Some(f));
                    }
                }
                Ok(None) => return Err(Error::Link("disconnected".into())),
                Err(_) => return Ok(None),
            }
        }
    }
}
