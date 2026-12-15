package dev.alessiodam.kith.device

import android.os.Build

val systemName = "Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT})"
val modelName = "${Build.MANUFACTURER} ${Build.MODEL}"
