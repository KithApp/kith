use matrix_sdk::{Client, encryption::secret_storage::SecretStore};
use sha2::{Digest, Sha256};

use crate::{Error, encryption};

use super::private::{Entry, PrivateGifs};

const TYPE_PREFIX: &str = "dev.kith.gifs.encrypted.";
const BUCKETS: u8 = 8;
const SYNC_ACTION: &str = "sync your GIFs";

#[derive(Default)]
pub(super) struct Vault {
    known: [Option<String>; BUCKETS as usize],
}

impl Vault {
    pub fn bucket_of_type(event_type: &str) -> Option<u8> {
        event_type.strip_prefix(TYPE_PREFIX)?.parse().ok()
    }

    pub async fn pull(client: &Client, buckets: Vec<u8>) -> Option<Vec<(u8, String)>> {
        let store = open(client).await?;
        let mut pulled = Vec::new();
        for bucket in buckets {
            match store.get_secret(event_type(bucket)).await {
                Ok(Some(json)) => pulled.push((bucket, json)),
                Ok(None) => {}
                Err(_) => return None,
            }
        }
        Some(pulled)
    }

    pub fn all() -> Vec<u8> {
        (0..BUCKETS).collect()
    }

    pub fn received(&mut self, gifs: &mut PrivateGifs, pulled: Vec<(u8, String)>) -> bool {
        let mut changed = false;
        for (bucket, json) in pulled {
            if let Some(known) = self.known.get_mut(usize::from(bucket))
                && known.as_ref() != Some(&json)
            {
                let entries: Vec<Entry> = serde_json::from_str(&json).unwrap_or_default();
                changed |= gifs.merge(entries);
                *known = Some(json);
            }
        }
        changed
    }

    pub async fn push(&mut self, client: &Client, gifs: &mut PrivateGifs) -> Result<bool, Error> {
        let waiting: Vec<u8> = Self::all()
            .into_iter()
            .filter(|bucket| self.is_outdated(gifs, *bucket))
            .collect();
        if waiting.is_empty() {
            return Ok(open(client).await.is_some());
        }
        let Some(pulled) = Self::pull(client, waiting.clone()).await else {
            return Ok(false);
        };
        self.received(gifs, pulled);
        let Some(store) = open(client).await else {
            return Ok(false);
        };
        for bucket in waiting {
            if self.is_outdated(gifs, bucket) {
                let json = contents(gifs, bucket);
                store
                    .put_secret(event_type(bucket), &json)
                    .await
                    .map_err(|error| Error::matrix(SYNC_ACTION)(&error))?;
                self.known[usize::from(bucket)] = Some(json);
            }
        }
        Ok(true)
    }

    fn is_outdated(&self, gifs: &PrivateGifs, bucket: u8) -> bool {
        let json = contents(gifs, bucket);
        match &self.known[usize::from(bucket)] {
            Some(known) => *known != json,
            None => json != "[]",
        }
    }
}

fn event_type(bucket: u8) -> String {
    format!("{TYPE_PREFIX}{bucket}")
}

fn contents(gifs: &PrivateGifs, bucket: u8) -> String {
    let entries = gifs.entries(|url| Sha256::digest(url.as_bytes())[0] % BUCKETS == bucket);
    serde_json::to_string(&entries).expect("entries serialize")
}

async fn open(client: &Client) -> Option<SecretStore> {
    let key = encryption::saved_key(client).await?;
    client
        .encryption()
        .secret_storage()
        .open_secret_store(&key)
        .await
        .ok()
}
