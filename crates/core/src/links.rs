pub use indextree::NodeId as LayerId;

use super::layer::Layer;
use indextree::Arena;

pub type LayerTree<'a> = Arena<Layer<'a>>;

pub fn set_parent(layers: &mut LayerTree, id: LayerId, parent: Option<LayerId>) -> bool {
  if let Some(parent) = parent {
    return parent.checked_append(id, layers).is_ok();
  }
  id.detach(layers);
  true
}
