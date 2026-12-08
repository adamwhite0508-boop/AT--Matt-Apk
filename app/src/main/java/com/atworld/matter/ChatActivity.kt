package com.atworld.matter
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Color
import android.media.MediaRecorder
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import java.io.File
import java.text.SimpleDateFormat
import java.util.*

class ChatActivity : AppCompatActivity() {
    private lateinit var chatLayout: LinearLayout
    private lateinit var rvMessages: ListView
    private lateinit var etMessage: EditText
    private lateinit var imgProfile: ImageView
    private lateinit var tvStatus: TextView
    private var isBlocked = false
    private var recorder: MediaRecorder? = null
    private var isRecording = false
    private fun timeNow(): String = SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())
    private val messages = mutableListOf("Hi! ✓✓ • ${SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())}")
    private lateinit var adapter: BaseAdapter
    private val colors = mapOf("White" to "#FFFFFF","Light Blue" to "#D6EAF8","Light Green" to "#D5F5E3","Light Pink" to "#FADBD8","Light Purple" to "#E8DAEF")

    private val pickPhoto = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) { messages.add("📷 Photo ✓✓ • ${timeNow()}"); adapter.notifyDataSetChanged(); showNotification("Photo bheji gayi") }
    }
    private val pickProfile = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) {
            imgProfile.imageTintList = null; imgProfile.setColorFilter(null)
            imgProfile.setImageURI(uri)
            // FIX: Ab same AT wali key me save hoga - Profile wali DP se match karega
            getSharedPreferences("AT", MODE_PRIVATE).edit().putString("dp", uri.toString()).apply()
            Toast.makeText(this, "Profile Photo lag gayi!", Toast.LENGTH_SHORT).show()
        }
    }
    private val pickStatus = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) { getSharedPreferences("AT", MODE_PRIVATE).edit().putString("myStatus", uri.toString()).apply(); Toast.makeText(this, "Status lag gaya! 24 ghante rahega", Toast.LENGTH_SHORT).show() }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)
        chatLayout = findViewById(R.id.chatLayout)
        rvMessages = findViewById(R.id.rvMessages)
        etMessage = findViewById(R.id.etMessage)
        imgProfile = findViewById(R.id.imgProfile)
        tvStatus = findViewById(R.id.tvStatus)
        val prefs = getSharedPreferences("AT", MODE_PRIVATE)
        findViewById<TextView>(R.id.tvName).text = intent.getStringExtra("name") ?: "Priya"
        tvStatus.text = "Online"
        // FIX: Profile wali DP yaha bhi dikhegi
        prefs.getString("dp", null)?.let { imgProfile.imageTintList = null; imgProfile.setImageURI(Uri.parse(it)) }
        chatLayout.setBackgroundColor(Color.parseColor(prefs.getString("bgColor", "#FFFFFF") ?: "#FFFFFF"))

        adapter = object : BaseAdapter() {
            override fun getCount() = messages.size
            override fun getItem(i: Int) = messages[i]
            override fun getItemId(i: Int) = i.toLong()
            override fun getView(i: Int, v: View?, parent: ViewGroup): View {
                val view = v ?: LayoutInflater.from(parent.context).inflate(R.layout.item_message, parent, false)
                view.findViewById<TextView>(R.id.tvMsg).text = messages[i]
                return view
            }
        }
        rvMessages.adapter = adapter
        rvMessages.setOnItemLongClickListener { _, _, pos, _ ->
            AlertDialog.Builder(this).setTitle(messages[pos]).setItems(arrayOf("Reply", "Copy", "Delete")) { _, w ->
                when (w) {
                    0 -> etMessage.setText("Reply: ${messages[pos]} \n")
                    1 -> { val cm = getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager; cm.setPrimaryClip(android.content.ClipData.newPlainText("msg", messages[pos])); Toast.makeText(this, "Copy ho gaya!", Toast.LENGTH_SHORT).show() }
                    2 -> { messages.removeAt(pos); adapter.notifyDataSetChanged() }
                }
            }.show(); true
        }

        findViewById<Button>(R.id.btnSend).setOnClickListener {
            if (isBlocked) { Toast.makeText(this, "Blocked hai!", Toast.LENGTH_SHORT).show(); return@setOnClickListener }
            val m = etMessage.text.toString(); if (m.isNotEmpty()) { messages.add("$m ✓✓ • ${timeNow()}"); adapter.notifyDataSetChanged(); etMessage.setText(""); showNotification("Naya Message: $m") }
        }
        listOf(R.id.emoji1 to "😂", R.id.emoji2 to "❤️", R.id.emoji3 to "🔥", R.id.emoji4 to "👍", R.id.emoji5 to "🙏").forEach { (id, em) -> findViewById<Button>(id).setOnClickListener { etMessage.append(em) } }
        imgProfile.setOnClickListener { pickProfile.launch("image/*") }
        findViewById<Button>(R.id.btnStatus).setOnClickListener {
            AlertDialog.Builder(this).setTitle("Status").setItems(arrayOf("Mera Status Dekho", "Naya Status Lagao (Photo)")) { _, w ->
                if (w == 0) { val s = prefs.getString("myStatus", "Koi Status nahi hai"); Toast.makeText(this, "Status: $s", Toast.LENGTH_LONG).show() } else pickStatus.launch("image/*")
            }.show()
        }
        findViewById<Button>(R.id.btnPhoto).setOnClickListener { pickPhoto.launch("image/*") }
        findViewById<Button>(R.id.btnVoice).setOnClickListener {
            if (!isRecording) {
                if (ContextCompat.checkSelfPermission(this, android.Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) { requestPermissions(arrayOf(android.Manifest.permission.RECORD_AUDIO), 101); return@setOnClickListener }
                try {
                    val f = File(cacheDir, "voice_${System.currentTimeMillis()}.mp3")
                    recorder = MediaRecorder().apply { setAudioSource(MediaRecorder.AudioSource.MIC); setOutputFormat(MediaRecorder.OutputFormat.MPEG_4); setAudioEncoder(MediaRecorder.AudioEncoder.AAC); setOutputFile(f.absolutePath); prepare(); start() }
                    isRecording = true; Toast.makeText(this, "Recording... Dobara dabao band karne ke liye", Toast.LENGTH_SHORT).show()
                } catch (e: Exception) { Toast.makeText(this, "Mic Error: ${e.message}", Toast.LENGTH_SHORT).show() }
            } else {
                try { recorder?.stop(); recorder?.release() } catch (e: Exception) {}
                isRecording = false; messages.add("🎤 Voice Message ✓✓ • ${timeNow()}"); adapter.notifyDataSetChanged(); Toast.makeText(this, "Voice bheja!", Toast.LENGTH_SHORT).show()
            }
        }
        findViewById<Button>(R.id.btnSearch).setOnClickListener {
            val inp = EditText(this); AlertDialog.Builder(this).setTitle("Search Message").setView(inp).setPositiveButton("Search") { _, _ -> val q = inp.text.toString(); val found = messages.filter { it.contains(q, true) }; Toast.makeText(this, if (found.isNotEmpty()) "Mila: ${found[0]}" else "Nahi mila", Toast.LENGTH_LONG).show() }.show()
        }
        findViewById<Button>(R.id.btnBlock).setOnClickListener { isBlocked = !isBlocked; tvStatus.text = if (isBlocked) "Blocked" else "Online"; Toast.makeText(this, if (isBlocked) "Blocked!" else "Unblocked!", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnColor).setOnClickListener {
            val names = colors.keys.toTypedArray(); AlertDialog.Builder(this).setTitle("Background Colour Chuno").setItems(names) { _, w -> val c = colors[names[w]] ?: "#FFFFFF"; chatLayout.setBackgroundColor(Color.parseColor(c)); prefs.edit().putString("bgColor", c).apply() }.show()
        }
    }

    private fun showNotification(msg: String) {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) nm.createNotificationChannel(NotificationChannel("atworld", "AT World", NotificationManager.IMPORTANCE_DEFAULT))
        val n = NotificationCompat.Builder(this, "atworld").setSmallIcon(android.R.drawable.ic_dialog_email).setContentTitle("AT World").setContentText(msg).setAutoCancel(true).build()
        nm.notify((System.currentTimeMillis() % 10000).toInt(), n)
    }
}
