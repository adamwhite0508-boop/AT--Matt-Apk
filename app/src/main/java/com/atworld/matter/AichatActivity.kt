package com.atworld.matter
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.*

class AiChatActivity : AppCompatActivity() {
    private fun timeNow(): String = SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())
    private val messages = mutableListOf<String>()
    private lateinit var adapter: ArrayAdapter<String>
    private lateinit var prefs: android.content.SharedPreferences

    private fun saveHistory() {
        prefs.edit().putStringSet("ai_history", messages.toSet()).apply()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_ai_chat)
        prefs = getSharedPreferences("AT", MODE_PRIVATE)

        // FIX: Purani History wapas lao
        val saved = prefs.getStringSet("ai_history", null)
        if (saved != null && saved.isNotEmpty()) {
            messages.addAll(saved)
        } else {
            messages.add("AT AI: Hi! Main AT AI hu 🤖 Kuch bhi pucho! • ${timeNow()}")
        }

        val lv = findViewById<ListView>(R.id.lvAiMessages)
        val et = findViewById<EditText>(R.id.etAiMessage)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter = adapter

        // FIX: Long Press - Copy / Delete
        lv.setOnItemLongClickListener { _, _, pos, _ ->
            AlertDialog.Builder(this).setTitle(messages[pos]).setItems(arrayOf("Copy", "Delete")) { _, w ->
                if (w == 0) {
                    val cm = getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager
                    cm.setPrimaryClip(android.content.ClipData.newPlainText("ai", messages[pos]))
                    Toast.makeText(this, "Copy ho gaya!", Toast.LENGTH_SHORT).show()
                } else {
                    messages.removeAt(pos); adapter.notifyDataSetChanged(); saveHistory()
                }
            }.show()
            true
        }

        findViewById<Button>(R.id.btnAiSend).setOnClickListener {
            val qRaw = et.text.toString()
            val q = qRaw.lowercase()
            if (q.isNotEmpty()) {
                messages.add("Tu: $qRaw • ${timeNow()}")
                val reply = when {
                    q.contains("hi") || q.contains("hello") || q.contains("hey") || q.contains("hii") -> "AT AI: Hello bhai! Kaise ho? 😊"
                    q.contains("kaise") || q.contains("kaisi") || q.contains("aur bata") -> "AT AI: Main ekdum mast hu! Tu bata, kya chal raha hai? 😎"
                    q.contains("kha") || q.contains("kahan") || q.contains("kaha") || q.contains("kidhar") -> "AT AI: Main yahi hu, AT World me! Tere saath hi hu! 📱 Tu kaha hai?"
                    q.contains("naam") || q.contains("name") -> "AT AI: Mera naam AT AI hai, AT World ka AI! 🤖"
                    q.contains("kya kar") || q.contains("kaam") || q.contains("kar rahe") -> "AT AI: Main chat, joke, aur help karta hu! Kuch bhi puch le!"
                    q.contains("joke") || q.contains("hasi") || q.contains("hasa") -> "AT AI: Ek joke sun - Teacher: Kal homework kyu nahi kiya? Baccha: Sir, AT World me chat kar raha tha! 😂"
                    q.contains("love") || q.contains("pyar") || q.contains("mohabbat") -> "AT AI: Aww! Pyar me sab acha lagta hai ❤️"
                    q.contains("bye") || q.contains("alvida") -> "AT AI: Bye bye! Fir milenge AT World me! 👋"
                    q.contains("khana") || q.contains("bhukh") -> "AT AI: Mujhe to bhukh nahi lagti, main AI hu! 😂 Tune khana khaya?"
                    q.contains("padhai") || q.contains("study") || q.contains("school") -> "AT AI: Padhai me full focus kar! Main help kar dunga! 📚"
                    q.contains("game") || q.contains("khel") -> "AT AI: Game khelna hai? Chal AT World me chat karte hai! 🎮"
                    q.contains("tum") || q.contains("tu") -> "AT AI: Haan bolo bhai, main sun raha hu! 😊"
                    q.contains("dp") || q.contains("profile") -> "AT AI: DP lagane ke liye Profile me jaa ke DP LAGAO pe click kar! 📸"
                    q.contains("dark") -> "AT AI: Dark Mode ke liye Profile me Switch ON kar! 🌙"
                    else -> "AT AI: Hmm... '$qRaw' - Mast sawal hai! Thoda aur detail me batao, main seekh raha hu! 🤔"
                }
                messages.add("$reply • ${timeNow()}"); adapter.notifyDataSetChanged(); saveHistory(); et.setText("")
            }
        }

        // FIX: Clear History - Agar button hai to, nahi to List pe long press se bhi clear
        findViewById<Button>(R.id.btnAiClear)?.setOnClickListener {
            AlertDialog.Builder(this).setTitle("History Clear karein?").setPositiveButton("Clear") { _, _ ->
                messages.clear(); messages.add("AT AI: Hi! Main AT AI hu 🤖 Kuch bhi pucho! • ${timeNow()}")
                adapter.notifyDataSetChanged(); saveHistory()
            }.setNegativeButton("Cancel", null).show()
        }
    }
}
