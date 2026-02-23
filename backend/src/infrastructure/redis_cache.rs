use deadpool_redis::{Config, Pool, PoolError, Runtime};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

/// Default TTL for cached objects: 1 hour (3600 seconds)
pub const DEFAULT_TTL: u64 = 3600;

/// A Redis database wrapper providing typed object caching operations.
///
/// This struct uses connection pooling via `deadpool_redis` for efficient
/// Redis operations in an async context.
#[derive(Clone)]
pub struct RedisDb {
    connection_pool: Pool,
}

/// Custom error type for Redis cache operations
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    #[error("Pool error: {0}")]
    Pool(#[from] PoolError),
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl RedisDb {
    /// Creates a new `RedisDb` instance with a connection pool.
    ///
    /// # Arguments
    /// * `redis_url` - The Redis connection URL (e.g., "redis://localhost:6379")
    ///
    /// # Panics
    /// Panics if the connection pool cannot be created.
    pub fn init(redis_url: &str) -> Self {
        let connection_pool = Config::from_url(redis_url)
            .create_pool(Some(Runtime::Tokio1))
            .expect("Failed to create Redis pool");

        Self { connection_pool }
    }

    /// Stores a serializable object in Redis with an optional TTL.
    ///
    /// The object is serialized to JSON before storage.
    ///
    /// # Arguments
    /// // Use default TTL (1 hour)
    /// cache.set_obj("key", &value, None).await?;
    ///
    /// // Use custom TTL (5 minutes)
    /// cache.set_obj("key", &value, 300).await?;
    ///
    pub async fn set_obj<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_seconds: u64,
    ) -> Result<(), CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let json = serde_json::to_string(value)?;
        let _: () = conn.set_ex(key, json, ttl_seconds).await?;
        Ok(())
    }

    /// Retrieves and deserializes an object from Redis.
    ///
    /// # Arguments
    /// * `key` - The cache key
    ///
    /// # Returns
    /// * `Ok(Some(T))` - If the key exists and deserialization succeeds
    /// * `Ok(None)` - If the key does not exist
    /// * `Err(CacheError)` - On pool, Redis, or deserialization errors
    pub async fn get_obj<T: for<'de> Deserialize<'de>>(
        &self,
        key: &str,
    ) -> Result<Option<T>, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let result: Option<String> = conn.get(key).await?;

        match result {
            Some(json) => {
                let obj = serde_json::from_str(&json)?;
                Ok(Some(obj))
            }
            None => Ok(None),
        }
    }

    /// Checks if a key exists in Redis.
    ///
    /// # Arguments
    /// * `key` - The cache key to check
    pub async fn exists(&self, key: &str) -> Result<bool, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let exists: bool = conn.exists(key).await?;
        Ok(exists)
    }

    /// Deletes a single key from Redis.
    ///
    /// # Arguments
    /// * `key` - The cache key to delete
    ///
    /// # Returns
    /// The number of keys that were deleted (0 or 1)
    pub async fn delete_obj(&self, key: &str) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let deleted: u64 = conn.del(key).await?;
        Ok(deleted)
    }

    /// Gets all values for keys matching a prefix pattern.
    ///
    /// # Arguments
    /// * `prefix` - The prefix pattern (e.g., "room:" will match "room:123", "room:456", etc.)
    ///
    /// # Returns
    /// A vector of deserialized objects matching the prefix
    pub async fn get_prefix<T: for<'de> Deserialize<'de>>(
        &self,
        prefix: &str,
    ) -> Result<Vec<T>, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let pattern = format!("{}*", prefix);

        // Find all matching keys
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut *conn)
            .await?;

        if keys.is_empty() {
            return Ok(vec![]);
        }

        // Get all values in one MGET call
        let values: Vec<Option<String>> = conn.mget(&keys).await?;

        // Deserialize each value
        let mut results = Vec::with_capacity(values.len());
        for value in values.into_iter().flatten() {
            let obj: T = serde_json::from_str(&value)?;
            results.push(obj);
        }

        Ok(results)
    }

    pub async fn count_prefix(&self, prefix: &str) -> Result<u32, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let pattern = format!("{}*", prefix);
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut *conn)
            .await?;
        Ok(keys.len() as u32)
    }

    /// Deletes all keys matching a prefix pattern.
    ///
    /// Uses SCAN for memory-efficient iteration over keys.
    ///
    /// # Arguments
    /// * `prefix` - The prefix pattern (e.g., "room:" will delete "room:123", "room:456", etc.)
    ///
    /// # Returns
    /// The total number of keys deleted
    pub async fn delete_prefix(&self, prefix: &str) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let pattern = format!("{}*", prefix);

        // Use SCAN to find all matching keys
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut *conn)
            .await?;

        if keys.is_empty() {
            return Ok(0);
        }

        // Delete all found keys
        let deleted: u64 = conn.del(&keys).await?;
        Ok(deleted)
    }

    /// Sets the expiration time on an existing key.
    ///
    /// # Arguments
    /// * `key` - The cache key
    /// * `ttl_seconds` - Time-to-live in seconds
    pub async fn expire(&self, key: &str, ttl_seconds: u64) -> Result<bool, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let result: bool = conn.expire(key, ttl_seconds as i64).await?;
        Ok(result)
    }

    /// Gets the remaining TTL of a key in seconds.
    ///
    /// # Returns
    /// * `Ok(Some(ttl))` - The remaining TTL in seconds
    /// * `Ok(None)` - If the key does not exist or has no TTL
    pub async fn ttl(&self, key: &str) -> Result<Option<i64>, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let ttl: i64 = conn.ttl(key).await?;

        // Redis returns -2 if key doesn't exist, -1 if no TTL
        if ttl < 0 { Ok(None) } else { Ok(Some(ttl)) }
    }

    /// Adds one or more string members to a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `members` - Slice of string members to add
    ///
    /// # Returns
    /// The number of members that were added (excluding already-existing members)
    pub async fn sadd(&self, key: &str, members: &[&str]) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let added: u64 = conn.sadd(key, members).await?;
        Ok(added)
    }

    /// Adds a serializable object as a member of a Redis Set.
    ///
    /// The object is serialized to JSON before being added.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `value` - The object to add
    ///
    /// # Returns
    /// The number of members that were added (0 if already exists, 1 if new)
    pub async fn sadd_obj<T: Serialize>(&self, key: &str, value: &T) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let json = serde_json::to_string(value)?;
        let added: u64 = conn.sadd(key, json).await?;
        Ok(added)
    }

    /// Removes one or more string members from a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `members` - Slice of string members to remove
    ///
    /// # Returns
    /// The number of members that were removed
    pub async fn srem(&self, key: &str, members: &[&str]) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let removed: u64 = conn.srem(key, members).await?;
        Ok(removed)
    }

    /// Removes a serializable object from a Redis Set.
    ///
    /// The object is serialized to JSON to match the stored representation.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `value` - The object to remove
    ///
    /// # Returns
    /// The number of members that were removed (0 or 1)
    pub async fn srem_obj<T: Serialize>(&self, key: &str, value: &T) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let json = serde_json::to_string(value)?;
        let removed: u64 = conn.srem(key, json).await?;
        Ok(removed)
    }

    /// Returns all string members of a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    pub async fn smembers(&self, key: &str) -> Result<Vec<String>, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let members: Vec<String> = conn.smembers(key).await?;
        Ok(members)
    }

    /// Returns all members of a Redis Set, deserialized from JSON.
    ///
    /// # Arguments
    /// * `key` - The set key
    ///
    /// # Returns
    /// A vector of deserialized objects
    pub async fn smembers_obj<T: for<'de> Deserialize<'de>>(
        &self,
        key: &str,
    ) -> Result<Vec<T>, CacheError> {
        let members = self.smembers(key).await?;
        let mut results = Vec::with_capacity(members.len());
        for json in &members {
            let obj: T = serde_json::from_str(json)?;
            results.push(obj);
        }
        Ok(results)
    }

    /// Checks if a string member exists in a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `member` - The member to check
    pub async fn sismember(&self, key: &str, member: &str) -> Result<bool, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let is_member: bool = conn.sismember(key, member).await?;
        Ok(is_member)
    }

    /// Checks if a serializable object exists in a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    /// * `value` - The object to check
    pub async fn sismember_obj<T: Serialize>(
        &self,
        key: &str,
        value: &T,
    ) -> Result<bool, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let json = serde_json::to_string(value)?;
        let is_member: bool = conn.sismember(key, json).await?;
        Ok(is_member)
    }

    /// Returns the number of members in a Redis Set.
    ///
    /// # Arguments
    /// * `key` - The set key
    pub async fn scard(&self, key: &str) -> Result<u64, CacheError> {
        let mut conn = self.connection_pool.get().await?;
        let count: u64 = conn.scard(key).await?;
        Ok(count)
    }

    // ─── End Redis Set Operations ─────────────────────────────────────────

    /// Returns a reference to the connection pool for advanced operations.
    pub fn pool(&self) -> &Pool {
        &self.connection_pool
    }
}
