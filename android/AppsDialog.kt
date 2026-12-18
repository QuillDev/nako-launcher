package bot.nako.launcher

import android.app.Dialog
import android.content.pm.ApplicationInfo
import android.content.pm.ResolveInfo
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.TextUtils
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.roundToInt

class TvApp(val info: ResolveInfo, val label: String) {
    val pkg: String get() = info.activityInfo.packageName
    val removable: Boolean get() = info.activityInfo.applicationInfo.flags and ApplicationInfo.FLAG_SYSTEM == 0
}

class AppsDialog(
    host: HomeActivity,
    private val apps: List<TvApp>,
    private val pins: List<String>,
    private val launch: (String) -> Unit,
    private val toggle: (String) -> Unit,
    private val appInfo: (String) -> Unit,
    private val uninstall: (String) -> Unit,
) : Dialog(host, android.R.style.Theme_Material_NoActionBar_Fullscreen) {
    private val scale = host.resources.displayMetrics.widthPixels / 1280f
    private fun px(value: Int) = (value * scale).roundToInt()
    private val panel = Color.rgb(28, 25, 36)
    private val light = Color.rgb(250, 250, 250)
    private val dark = Color.rgb(16, 14, 21)
    private val root = FrameLayout(context)
    private val rows = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
    private val scroll = ScrollView(context)
    private val search = EditText(context)
    private var menu: LinearLayout? = null
    private var anchor: View? = null

    private fun shape(color: Int, radius: Int) = GradientDrawable().apply {
        setColor(color)
        cornerRadius = px(radius).toFloat()
    }

    private fun panel(padding: Int, radius: Int) = LinearLayout(context).apply {
        orientation = LinearLayout.VERTICAL
        background = shape(panel, radius).apply { setStroke(1, Color.rgb(61, 57, 71)) }
        val inset = px(padding)
        setPadding(inset, inset, inset, inset)
    }

    private fun label(value: String, size: Int = 21) = TextView(context).apply {
        text = value
        setTextSize(TypedValue.COMPLEX_UNIT_PX, px(size).toFloat())
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        setTextColor(light)
        isSingleLine = true
        ellipsize = TextUtils.TruncateAt.END
        gravity = Gravity.CENTER_VERTICAL
    }

    private fun symbol(id: Int) = ImageView(context).apply {
        setImageResource(id)
        setColorFilter(light)
    }

    init {
        window!!.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
            setDimAmount(0.5f)
            setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN or
                WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING)
        }
        val list = panel(16, 25)
        val header = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(px(13), px(4), px(7), px(18))
            addView(label("Apps", 30), LinearLayout.LayoutParams(0, MATCH_PARENT, 1f))
            addView(search, px(260), px(46))
        }
        list.addView(header, MATCH_PARENT, px(68))
        scroll.addView(rows, MATCH_PARENT, WRAP_CONTENT)
        list.addView(scroll, MATCH_PARENT, px(501))
        root.addView(list, FrameLayout.LayoutParams(px(484), px(601), Gravity.CENTER))
        setContentView(root)
        window!!.setLayout(MATCH_PARENT, MATCH_PARENT)
        configureSearch()
        filter("")
        rows.getChildAt(0).isFocusedByDefault = true
    }

    private fun configureSearch() = with(search) {
        hint = "Search apps"
        setSingleLine()
        setTextSize(TypedValue.COMPLEX_UNIT_PX, px(18).toFloat())
        setPadding(px(16), 0, px(16), 0)
        compoundDrawablePadding = px(11)
        val icon = context.getDrawable(R.drawable.search)!!.mutate()
        icon.setBounds(0, 0, px(21), px(21))
        setCompoundDrawables(icon, null, null, null)
        fun paint(focused: Boolean) {
            background = shape(if (focused) light else dark, 23).apply { setStroke(1, Color.rgb(66, 61, 75)) }
            setTextColor(if (focused) dark else light)
            setHintTextColor(if (focused) dark else Color.LTGRAY)
            icon.setTint(if (focused) dark else Color.LTGRAY)
        }
        paint(false)
        setOnFocusChangeListener { _, focused -> paint(focused) }
        imeOptions = EditorInfo.IME_ACTION_SEARCH or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        setOnEditorActionListener { _, _, _ ->
            context.getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(windowToken, 0)
            rows.getChildAt(0)?.requestFocus()
            true
        }
        addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable) = filter(s.toString().trim())
        })
    }

    private fun filter(query: String) {
        rows.removeAllViews()
        for (app in apps.filter { it.label.contains(query, ignoreCase = true) }) {
            rows.addView(appRow(app), LinearLayout.LayoutParams(MATCH_PARENT, px(60)).apply {
                if (rows.childCount > 0) topMargin = px(3)
            })
        }
        if (rows.childCount == 0) rows.addView(label("No matching apps").apply {
            gravity = Gravity.CENTER
        }, MATCH_PARENT, px(60))
        scroll.scrollTo(0, 0)
    }

    private fun appRow(app: TvApp): View {
        val title = label(app.label)
        val pin = symbol(R.drawable.pin)
        val icon = ImageView(context).apply {
            background = shape(dark, 10)
            clipToOutline = true
            setImageDrawable(app.info.loadIcon(context.packageManager))
        }
        return LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(px(17), 0, px(17), 0)
            isFocusable = true
            addView(icon, px(40), px(40))
            addView(title, LinearLayout.LayoutParams(0, MATCH_PARENT, 1f).apply { leftMargin = px(17) })
            addView(pin, px(21), px(21))
            fun paint(focused: Boolean) {
                val active = anchor == this
                val fill = when {
                    active -> Color.rgb(65, 60, 78)
                    focused -> light
                    else -> Color.TRANSPARENT
                }
                background = shape(fill, 14)
                title.setTextColor(if (focused && !active) dark else light)
                pin.visibility = if (app.pkg in pins) View.VISIBLE else View.INVISIBLE
                pin.setColorFilter(if (focused && !active) dark else Color.LTGRAY)
            }
            paint(false)
            setOnFocusChangeListener { _, focused -> paint(focused) }
            setOnClickListener { dismiss(); launch(app.pkg) }
            setOnLongClickListener { showOptions(this, app); true }
        }
    }

    private fun showOptions(row: View, app: TvApp) {
        if (menu != null) return
        anchor = row
        val actions = panel(10, 22)
        menu = actions
        actions.addView(option("App info", R.drawable.info) {
            dismiss()
            appInfo(app.pkg)
        }, MATCH_PARENT, px(56))
        val pinned = app.pkg in pins
        actions.addView(option(if (pinned) "Unpin from home" else "Pin to home", R.drawable.pin) {
            toggle(app.pkg)
            closeOptions()
        }, LinearLayout.LayoutParams(MATCH_PARENT, px(56)).apply { topMargin = px(5) })
        if (app.removable) {
            actions.addView(option("Uninstall", R.drawable.trash) {
                dismiss()
                uninstall(app.pkg)
            }, LinearLayout.LayoutParams(MATCH_PARENT, px(56)).apply { topMargin = px(5) })
        }
        val pos = IntArray(2)
        row.getLocationInWindow(pos)
        val height = 2 * px(10) + actions.childCount * px(56) + (actions.childCount - 1) * px(5)
        root.addView(actions, FrameLayout.LayoutParams(px(265), height).apply {
            leftMargin = px(898)
            topMargin = (pos[1] - px(9)).coerceIn(0, (root.height - height).coerceAtLeast(0))
        })
        actions.getChildAt(0).requestFocus()
    }

    private fun option(name: String, resource: Int, action: () -> Unit) = LinearLayout(context).apply {
        val icon = symbol(resource)
        val title = label(name, 20)
        gravity = Gravity.CENTER_VERTICAL
        setPadding(px(17), 0, 0, 0)
        addView(icon, px(23), px(23))
        addView(title, LinearLayout.LayoutParams(0, MATCH_PARENT, 1f).apply { leftMargin = px(16) })
        isFocusable = true
        fun paint(focused: Boolean) {
            val ink = when {
                focused -> dark
                resource == R.drawable.trash -> Color.rgb(255, 167, 172)
                else -> light
            }
            background = shape(if (focused) light else Color.TRANSPARENT, 13)
            title.setTextColor(ink)
            icon.setColorFilter(ink)
        }
        paint(false)
        setOnFocusChangeListener { _, focused -> paint(focused) }
        setOnClickListener { action() }
    }

    private fun closeOptions() {
        val row = anchor
        anchor = null
        row?.requestFocus()
        root.removeView(menu)
        menu = null
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        val actions = menu ?: return super.dispatchKeyEvent(event)
        when (event.keyCode) {
            KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_DPAD_LEFT -> if (event.action == KeyEvent.ACTION_UP) closeOptions()
            KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN -> {
                if (event.action == KeyEvent.ACTION_DOWN) {
                    val step = if (event.keyCode == KeyEvent.KEYCODE_DPAD_UP) -1 else 1
                    val next = actions.indexOfChild(actions.focusedChild) + step
                    actions.getChildAt(next.coerceIn(0, actions.childCount - 1)).requestFocus()
                }
            }
            KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount > 0) return true
                return super.dispatchKeyEvent(event)
            }
            KeyEvent.KEYCODE_DPAD_RIGHT -> return true
            else -> return super.dispatchKeyEvent(event)
        }
        return true
    }
}
