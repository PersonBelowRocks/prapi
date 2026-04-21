package lgbt.purrson.prapi;

import org.bukkit.event.Event;
import org.bukkit.event.EventException;
import org.bukkit.event.Listener;
import org.bukkit.plugin.EventExecutor;
import org.jetbrains.annotations.NotNull;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;

@SuppressWarnings("unused")
public class NativeEventExecutor implements EventExecutor {
    private final Method method;

    public NativeEventExecutor(@NotNull Class<?> clazz, @NotNull Class<? extends Event> eventClass, @NotNull String methodName) throws NoSuchMethodException {
        var method = clazz.getDeclaredMethod(methodName, eventClass, Long.class);
        method.setAccessible(true);
        this.method = method;
    }

    @Override
    public void execute(@NotNull Listener listener, @NotNull Event event) throws EventException {
        var nativeListener = (Prapi.NativeListener) listener;

        try {
            method.invoke(null, event, nativeListener.id());
        } catch (IllegalAccessException | InvocationTargetException exc) {
            throw new EventException(exc, "failed to call native event handler");
        }
    }
}
