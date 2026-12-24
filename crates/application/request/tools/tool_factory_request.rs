/// What [`ToolFactory`](crate::factories::ToolFactory) takes.
#[derive(Debug, Clone, Copy)]
pub struct ToolFactoryRequest<'a> {
    /// The tool name the model called.
    pub name: &'a str,
}
