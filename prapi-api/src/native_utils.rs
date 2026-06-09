use jni::bind_java_type;

use crate::mc::{JBlockType, JItemType};

bind_java_type! {
    pub JNativeUtils => lgbt.purrson.prapi.NativeUtils,

    type_map = {
        JBlockType => org.bukkit.block.BlockType,
        JItemType => org.bukkit.inventory.ItemType,
    },

    methods = {
        static fn compute_block_type_flags(block_type: JBlockType) -> jbyte,
        static fn block_type_values(block_type: JBlockType) -> jint[],
        static fn compute_item_type_flags(item_type: JItemType) -> jbyte,
        static fn item_type_values(item_type: JItemType) -> jint[],
    }
}
