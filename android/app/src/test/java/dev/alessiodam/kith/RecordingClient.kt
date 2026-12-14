package dev.alessiodam.kith

import dev.alessiodam.kith.core.ClientInterface
import java.lang.reflect.Proxy

fun recordingClient(onCall: (String) -> Unit): ClientInterface {
    val type = ClientInterface::class.java
    return Proxy.newProxyInstance(type.classLoader, arrayOf(type)) { _, method, _ ->
        onCall(method.name)
    } as ClientInterface
}
