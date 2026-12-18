package bot.nako.launcher

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.media.tv.TvContract
import android.media.tv.TvInputInfo
import android.media.tv.TvInputManager
import android.net.Uri
import android.provider.Settings
import android.text.format.DateFormat
import android.widget.Toast
import dev.rune.RuneActivity
import java.nio.ByteBuffer
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class HomeActivity : RuneActivity() {
    private val defaults = listOf("com.google.android.youtube.tv", "com.netflix.ninja",
        "com.hulu.livingroomplus", "com.disney.disneyplus")
    private val prefs by lazy { getPreferences(MODE_PRIVATE) }
    private var favorites = emptyList<TvApp>()
    private var dialog: AppsDialog? = null
    private val scenes by lazy { Scenes(prefs.getString("last", null)) }
    private val clock = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = updateClock()
    }

    private external fun setClock(date: String, time: String)
    private external fun setPins(labels: Array<String>, packages: Array<String>, removable: BooleanArray)
    private external fun setImage(slot: Int, width: Int, height: Int, rgba: ByteArray)

    // Only a stopped activity returning to the screen starts another visit.
    // A menu, a focus change and a pause/resume don't count.
    override fun onStart() {
        super.onStart()
        val scene = scenes.start()
        val wallpaper = assets.open("$scene.jpg").use { BitmapFactory.decodeStream(it) }
        sendImage(-1, wallpaper)
        prefs.edit().putString("last", scene).apply()
        registerReceiver(clock, IntentFilter().apply {
            addAction(Intent.ACTION_TIME_TICK)
            addAction(Intent.ACTION_TIME_CHANGED)
            addAction(Intent.ACTION_TIMEZONE_CHANGED)
            addAction(Intent.ACTION_DATE_CHANGED)
        })
    }

    override fun onResume() {
        super.onResume()
        updateClock()
        refreshPins(installedApps())
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        dialog?.dismiss()
    }

    override fun onUnhandledBack() {
        if (!intent.hasCategory(Intent.CATEGORY_HOME)) super.onUnhandledBack()
    }

    override fun onStop() {
        dialog?.dismiss()
        unregisterReceiver(clock)
        scenes.stop()
        super.onStop()
    }

    private fun sendImage(slot: Int, bitmap: Bitmap) {
        val buffer = ByteBuffer.allocate(bitmap.byteCount)
        bitmap.copyPixelsToBuffer(buffer)
        setImage(slot, bitmap.width, bitmap.height, buffer.array())
        bitmap.recycle()
    }

    private fun updateClock() {
        val now = Date()
        val date = SimpleDateFormat("EEEE, MMM d", Locale.getDefault()).format(now)
        setClock(date, DateFormat.getTimeFormat(this).format(now))
    }

    // Post outside Rune's key dispatch so launching a window cannot re-enter it.
    fun launch(slot: Int) {
        runeView.post {
            when (slot) {
                0, 1 -> openHdmi(slot + 1)
                2 -> showApps()
                3 -> open(Intent(Settings.ACTION_SETTINGS))
                else -> favorites.getOrNull(slot - 4)?.let { openApp(it.pkg) }
            }
        }
    }

    private fun openApp(pkg: String) = open(packageManager.getLeanbackLaunchIntentForPackage(pkg))

    private fun installedApps(): List<TvApp> {
        val query = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LEANBACK_LAUNCHER)
        return packageManager.queryIntentActivities(query, 0)
            .filter { it.activityInfo.packageName != packageName }
            .distinctBy { it.activityInfo.packageName }
            .map { TvApp(it, it.loadLabel(packageManager).toString()) }
            .sortedBy { it.label.lowercase() }
    }

    private fun refreshPins(apps: List<TvApp>) {
        val order = prefs.getString("pins", null)?.split(',') ?: defaults
        val byPackage = apps.associateBy { it.pkg }
        favorites = order.mapNotNull { byPackage[it] }
        setPins(favorites.map { it.label }.toTypedArray(), favorites.map { it.pkg }.toTypedArray(),
            BooleanArray(favorites.size) { favorites[it].removable })
        favorites.forEachIndexed { slot, app ->
            val banner = runCatching { app.info.activityInfo.loadBanner(packageManager) }.getOrNull()
                ?: return@forEachIndexed
            val bitmap = Bitmap.createBitmap(320, 180, Bitmap.Config.ARGB_8888)
            banner.setBounds(0, 0, bitmap.width, bitmap.height)
            banner.draw(Canvas(bitmap))
            sendImage(slot, bitmap)
        }
    }

    // Rune already moved the banners. Keep launch slots in sync without reloading them.
    fun savePins(order: String) {
        val byPackage = favorites.associateBy { it.pkg }
        favorites = order.split(',').mapNotNull { byPackage[it] }
        prefs.edit().putString("pins", order).apply()
    }

    fun appInfo(pkg: String) {
        runeView.post { open(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", pkg, null))) }
    }

    fun uninstallPin(pkg: String) {
        if (favorites.any { it.pkg == pkg && it.removable }) runeView.post { uninstall(pkg) }
    }

    private fun uninstall(pkg: String) = open(Intent(Intent.ACTION_DELETE, Uri.fromParts("package", pkg, null)))

    private fun showApps() {
        if (dialog != null) return
        val apps = installedApps()
        if (apps.isEmpty()) return unavailable()
        val pins = favorites.map { it.pkg }.toMutableList()
        dialog = AppsDialog(this, apps, pins, ::openApp, { pkg ->
            if (!pins.remove(pkg)) pins.add(pkg)
            prefs.edit().putString("pins", pins.joinToString(",")).apply()
            refreshPins(apps)
        }, ::appInfo, ::uninstall).also {
            it.setOnDismissListener { dialog = null }
            it.show()
        }
    }

    private fun openHdmi(port: Int) {
        val manager = getSystemService(TvInputManager::class.java) ?: return unavailable()
        val label = Regex("""\bHDMI[\s_-]*$port\b""", RegexOption.IGNORE_CASE)
        val input = manager.tvInputList.firstOrNull {
            it.type == TvInputInfo.TYPE_HDMI && it.parentId == null && label.containsMatchIn(it.loadLabel(this).toString())
        } ?: return unavailable()
        open(Intent(Intent.ACTION_VIEW, TvContract.buildChannelUriForPassthroughInput(input.id)))
    }

    private fun open(intent: Intent?) {
        if (intent == null || runCatching { startActivity(intent) }.isFailure) unavailable()
    }

    private fun unavailable() = Toast.makeText(this, "Not available on this TV", Toast.LENGTH_SHORT).show()
}
