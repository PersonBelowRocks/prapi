package lgbt.purrson.prapi;

import org.bukkit.event.Event;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.player.PlayerJoinEvent;
import org.bukkit.plugin.EventExecutor;
import org.bukkit.plugin.java.JavaPlugin;
import org.jetbrains.annotations.NotNull;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Objects;
import java.util.logging.Level;

public final class Prapi extends JavaPlugin implements Listener {
    public static final String DYLIB_NAME = "libprapi.so";

    private native void onNativeEnable();
    private native void onNativeDisable();
    private native void dispatchEvent(long nativeCallbackId, Event event);

    @SuppressWarnings("unused")
    record NativeListener(String name) implements Listener {}

    @SuppressWarnings("unused")
    record NativeEventExecutor(long nativeListenerId) implements EventExecutor {
        @Override
        public void execute(@NotNull Listener listener, @NotNull Event event) {
            JavaPlugin.getPlugin(Prapi.class).dispatchEvent(this.nativeListenerId, event);
        }
    }

    /**
     * Whether the native dynamic library was successfully loaded.
     */
    @lombok.Getter
    private boolean nativeLoaded = false;

    /**
     * Get the path to the native dynamic library on the filesystem.
     * There may not be a file at this path if it hasn't been copied from the jar's resources yet.
     *
     * @return The path to the native dynamic library.
     */
    public @NotNull Path getDylibPath() {
        return this.getDataFolder().toPath().resolve(Prapi.DYLIB_NAME);
    }

    /**
     * Copy the native dynamic library from the jar's resources to a file in the plugin's data directory.
     * The path to the file is {@link #getDylibPath()}.
     */
    private void deployDylib() throws IOException {
        try (var stream = Prapi.class.getClassLoader().getResourceAsStream("libprapi.so")) {
            Objects.requireNonNull(stream);
            Files.copy(stream, this.getDylibPath(), StandardCopyOption.REPLACE_EXISTING);
        } catch (Exception exc) {
            this.getLogger().log(Level.SEVERE, "Failed to copy native library to data directory: " + this.getDylibPath(), exc);
            throw exc;
        }
    }

    /**
     * Load the native dynamic library from the file at {@link #getDylibPath()}.
     * Deploys the library before loading, overwriting the existing file at the location.
     *
     * @return Whether the library was successfully loaded.
     */
    private boolean loadDylib() {
        try {
            this.deployDylib();
            System.load(this.getDylibPath().toAbsolutePath().toString());
            return true;
        } catch (Exception exc) {
            this.getLogger().log(Level.SEVERE, "Failed to load native library: " + Prapi.DYLIB_NAME, exc);
            return false;
        }
    }

    @Override
    public void onEnable() {
        this.getLogger().info("Enabling...");

        if (this.getDataFolder().mkdirs()) {
            this.getLogger().info("Created data directory: " + this.getDataFolder());
        }

        this.nativeLoaded = this.loadDylib();
        if (this.isNativeLoaded()) {
            this.onNativeEnable();
        }
    }

    @Override
    public void onDisable() {
        this.getLogger().info("Disabling...");
        if (this.isNativeLoaded()) {
            this.onNativeDisable();
        }
    }

    @EventHandler
    public void onEvent(PlayerJoinEvent event) {

    }
}
