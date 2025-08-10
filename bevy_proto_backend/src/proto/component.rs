use bevy::asset::{Asset, StrongHandle};
use bevy::prelude::Component;

/// A component used to track existing entities spawned via a [prototype].
///
/// [prototype]: crate::proto::Prototypical
#[derive(Component, Clone, Hash, PartialEq, Eq)]
pub struct ProtoInstance {
    /// Used to identify the prototype.
    asset_id: StrongHandle,
    /// Used to indicate the child index within the parent.
    child_index: usize,
}

impl ProtoInstance {
    pub(crate) fn new(asset_id: StrongHandle, child_index: usize) -> Self {
        Self {
            asset_id,
            child_index,
        }
    }
}
