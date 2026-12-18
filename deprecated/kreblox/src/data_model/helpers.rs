// yeet

pub fn non_null<T: PartialEq<u32> + std::fmt::Display>(desc: &str, val: T) -> Result<(), String> {
    if val != 0 {
        Ok(())
    } else {
        Err(format!(r#"Value "{}" is null"#, desc))
    }
}
