use macron::{Display, Error, From};

#[derive(Debug, Display, Error, From)]
pub enum ServerError {
    #[display(fmt = "Operation timeout.")]
    Timeout,
}
