package dev.alessiodam.kith.ui

import androidx.compose.foundation.Image
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import dev.alessiodam.kith.R

@Composable
fun Wordmark(modifier: Modifier = Modifier) {
    Image(painterResource(R.drawable.wordmark), contentDescription = "Kith", modifier)
}
