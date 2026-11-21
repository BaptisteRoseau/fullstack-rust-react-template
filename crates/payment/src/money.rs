pub use rusty_money::{MoneyError, iso};

pub type Money = rusty_money::Money<'static, iso::Currency>;
