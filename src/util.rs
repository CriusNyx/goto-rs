pub trait AsStringOption {
    fn as_string(self) -> Option<String>;
}

impl AsStringOption for Option<&str> {
    fn as_string(self) -> Option<String> {
        self.map(str::to_owned)
    }
}

pub trait AsStringResult<Err> {
    fn as_string(self) -> Result<String, Err>;
}

impl<Err> AsStringResult<Err> for Result<&str, Err> {
    fn as_string(self) -> Result<String, Err> {
        self.map(str::to_owned)
    }
}
