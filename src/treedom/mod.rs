mod node;

pub use node::AtomicTendril;
pub use node::Comment;
pub use node::Doctype;
pub use node::Document;
pub use node::Element;
pub use node::ElementAttrs;
pub use node::NodeData;
pub use node::ProcessingInstruction;
pub use node::Text;

/// A DOM based on [`indextree::Arena`]
pub struct TreeDom {
    pub arena: indextree::Arena<NodeData>,
}
