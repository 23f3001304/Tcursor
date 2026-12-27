// Shader code that only one text needs, because its texture, its bending or its air are its own formulas.
// The two parts take the place of the plain ones at the end of `ink.wgsl` and of the pass `text`.
#[derive(Debug, PartialEq)]
pub struct Own {
    pub key: String,
    pub ink: Option<String>,
    pub fx: Option<String>,
}
