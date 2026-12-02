use const_format::concatcp;

const APP: &str = "Alexdelia_declarative_listen";
const CONTACT: &str = "https://github.com/Alexdelia/listen";

pub const CLIENT: &str = concatcp!(APP, "-", env!("CARGO_PKG_VERSION"));

pub const USER_AGENT: &str = concatcp!(APP, "/", env!("CARGO_PKG_VERSION"), " ( ", CONTACT, " )");
