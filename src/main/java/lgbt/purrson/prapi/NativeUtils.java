package lgbt.purrson.prapi;

import org.bukkit.block.BlockType;
import org.bukkit.inventory.ItemType;
import org.jetbrains.annotations.NotNull;

/**
 * Utilities to be used by native code.
 */
public class NativeUtils {
    public static byte computeBlockTypeFlags(@NotNull final BlockType blockType) {
        int flags = 0;

        // order must match rust side
        flags |= blockType.isSolid() ? 1 : 0;
        flags |= blockType.isFlammable() ? 1 << 1 : 0;
        flags |= blockType.isBurnable() ? 1 << 2 : 0;
        flags |= blockType.isOccluding() ? 1 << 3 : 0;
        flags |= blockType.hasGravity() ? 1 << 4 : 0;
        flags |= blockType.hasCollision() ? 1 << 5 : 0;
        flags |= blockType.isAir() ? 1 << 6 : 0;

        return (byte) flags;
    }

    public static int @NotNull [] blockTypeValues(@NotNull final BlockType blockType) {
        // order must match rust side
        return new int[] {
                Float.floatToIntBits(blockType.getHardness()),
                Float.floatToIntBits(blockType.getBlastResistance()),
                Float.floatToIntBits(blockType.getSlipperiness()),
                (int) NativeUtils.computeBlockTypeFlags(blockType),
        };
    }

    public static byte computeItemTypeFlags(@NotNull final ItemType itemType) {
        int flags = 0;

        // order must match rust side
        flags |= itemType.isEdible() ? 1 : 0;
        flags |= itemType.isRecord() ? 1 << 1 : 0;
        flags |= itemType.isFuel() ? 1 << 2 : 0;
        flags |= itemType.isCompostable() ? 1 << 3 : 0;
        flags |= itemType.hasBlockType() ? 1 << 4 : 0;

        return (byte) flags;
    }

    public static int @NotNull [] itemTypeValues(@NotNull final ItemType itemType) {
        float compostChance = 0.0f;
        if (itemType.isCompostable()) {
            compostChance = itemType.getCompostChance();
        }

        int rarityNumber = switch (itemType.getItemRarity()) {
            case COMMON -> 0;
            case UNCOMMON -> 1;
            case RARE -> 2;
            case EPIC -> 3;
            case null -> -1;
        };

        // order must match rust side
        return new int[] {
                itemType.getMaxStackSize(),
                itemType.getMaxDurability(),
                itemType.getBurnDuration(),
                itemType.isCompostable() ? 1 : 0,
                Float.floatToIntBits(compostChance),
                rarityNumber,
                (int) NativeUtils.computeItemTypeFlags(itemType),
        };
    }
}
