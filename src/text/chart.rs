pub const CLOSURE: &str = "closure";
pub const SHARED: &str = "shared by every host";
pub const PARTIAL: &str = "shared by some";
pub const UNIQUE: &str = "unique to this host";
pub const REST: &str = "everything smaller";
pub const DIRECT: &str = "declared by this flake";
pub const TRANSITIVE: &str = "pulled in by an input";
pub const MIB: &str = "{c} MiB";
pub const GIB: &str = "{c} GiB";
pub const COUNT: &str = "{c}";
pub const DAYS: &str = "{c} d";

pub fn row(label: &str, note: &str) -> String {
    format!("{label} · {note}")
}
