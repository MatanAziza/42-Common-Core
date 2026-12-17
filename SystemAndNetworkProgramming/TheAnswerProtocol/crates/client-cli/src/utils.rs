pub trait Capitalize {
    fn capitalize(&self) -> String;
}

impl Capitalize for String {
    fn capitalize(&self) -> String {
        let mut capped = String::with_capacity(self.len());
        for c in self.clone().to_lowercase().chars() {
            if capped.is_empty() {
                capped.push(c.to_ascii_uppercase());
            } else {
                capped.push(c);
            }
        }
        capped
    }
}
