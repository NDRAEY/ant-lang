use std::collections::HashMap;

pub type NoHashMap<K, V> = HashMap<K, V, nohash_hasher::BuildNoHashHasher<K>>;

#[macro_export]
macro_rules! impl_display_for_id {
    ($name:ident) => {
        impl Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0.to_string())
            }
        }
    };
}

#[macro_export]
macro_rules! impl_no_hash {
    ($name:ident) => {
        impl nohash_hasher::IsEnabled for $name {}
    };
}
