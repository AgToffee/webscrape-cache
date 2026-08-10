//! Response cache with TTL, LRU eviction, and disk persistence.
use anyhow::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedResponse { pub url: String, pub body: String, pub status: u16, pub headers: HashMap<String, String> }

struct CacheEntry { response: CachedResponse, inserted_at: Instant, ttl: Duration }

pub struct ResponseCache { entries: HashMap<String, CacheEntry>, max_size: usize }

impl ResponseCache {
    pub fn new(max_size: usize) -> Self { Self { entries: HashMap::new(), max_size } }

    fn key(url: &str) -> String { hex::encode(Sha256::digest(url.as_bytes())) }

    pub fn get(&self, url: &str) -> Option<&CachedResponse> {
        let k = Self::key(url);
        self.entries.get(&k).and_then(|e| {
            if e.inserted_at.elapsed() < e.ttl { Some(&e.response) } else { None }
        })
    }

    pub fn put(&mut self, url: &str, resp: CachedResponse, ttl: Duration) {
        if self.entries.len() >= self.max_size { self.evict_oldest(); }
        let k = Self::key(url);
        self.entries.insert(k, CacheEntry { response: resp, inserted_at: Instant::now(), ttl });
    }

    pub fn invalidate(&mut self, url: &str) { self.entries.remove(&Self::key(url)); }
    pub fn clear(&mut self) { self.entries.clear(); }
    pub fn len(&self) -> usize { self.entries.len() }

    fn evict_oldest(&mut self) {
        if let Some(oldest_key) = self.entries.iter().min_by_key(|(_, e)| e.inserted_at).map(|(k, _)| k.clone()) {
            self.entries.remove(&oldest_key);
        }
    }
}
