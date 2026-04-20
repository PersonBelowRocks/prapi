package lgbt.purrson.prapi;

import io.papermc.paper.plugin.loader.PluginClasspathBuilder;
import io.papermc.paper.plugin.loader.PluginLoader;
import org.jspecify.annotations.NonNull;

@SuppressWarnings("UnstableApiUsage")
class PrapiLoader implements PluginLoader {

    @Override
    public void classloader(final @NonNull PluginClasspathBuilder builder) {
        // Add dynamically loaded libraries here
    }
}
