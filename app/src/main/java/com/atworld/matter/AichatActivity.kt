package com.atworld.matter

import android.content.ClipData
import android.content.ClipboardManager
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.*

class AiChatActivity : AppCompatActivity() {

    private fun timeNow(): String =
        SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())

    private val messages = mutableListOf<String>()
    private lateinit var adapter: ArrayAdapter<String>
    private lateinit var prefs: android.content.SharedPreferences

    private fun saveHistory() {
        // Order bachane ke liye Set ki jagah ek hi String me save kar rahe hai
        prefs.edit().putString("ai_history_v2", messages.joinToString("\n|||")).apply()
    }

    private fun loadHistory() {
        val saved = prefs.getString("ai_history_v2", null)
        if (!saved.isNullOrEmpty()) {
            messages.addAll(saved.split("\n|||"))
        } else {
            // Purana wala history ho to usko bhi le lo
            val old = prefs.getStringSet("ai_history", null)
            if (!old.isNullOrEmpty()) {
                messages.addAll(old)
            } else {
                messages.add("AT AI: Hi! Main AT AI hu 🤖 Kuch bhi pucho! • ${timeNow()}")
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_ai_chat)
        prefs = getSharedPreferences("AT", MODE_PRIVATE)

        loadHistory()

        val lv = findViewById<ListView>(R.id.lvAiMessages)
        val et = findViewById<EditText>(R.id.etAiMessage)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter = adapter
        // Last message pe scroll karo
        if (messages.isNotEmpty()) lv.setSelection(messages.size - 1)

        lv.setOnItemLongClickListener { _, _, pos, _ ->
            AlertDialog.Builder(this)
                .setTitle(messages[pos])
                .setItems(arrayOf("Copy", "Delete")) { _, w ->
                    if (w == 0) {
                        val cm = getSystemService(CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText("ai", messages[pos]))
                        Toast.makeText(this, "Copy ho gaya!", Toast.LENGTH_SHORT).show()
                    } else {
                        messages.removeAt(pos)
                        adapter.notifyDataSetChanged()
                        saveHistory()
                    }
                }.show()
            true
        }

        findViewById<Button>(R.id.btnAiSend).setOnClickListener {
            val qRaw = et.text.toString().trim()
            if (qRaw.isEmpty()) return@setOnClickListener
            val q = qRaw.lowercase()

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
                q.contains("dp") || q.contains("profile") -> "AT AI: DP lagane ke liye Profile me jaa ke DP LAGAO pe click kar! 📸"
                q.contains("dark") -> "AT AI: Dark Mode ke liye Profile me Switch ON kar! 🌙"
                q.contains("tum") || q.contains("tu") -> "AT AI: Haan bolo bhai, main sun raha hu! 😊"
                else -> "AT AI: Hmm... '$qRaw' - Mast sawal hai! Thoda aur detail me batao, main seekh raha hu! 🤔"
            }

            messages.add("$reply • ${timeNow()}")
            adapter.notifyDataSetChanged()
            lv.setSelection(messages.size - 1)
            saveHistory()
            et.setText("")
        }
    }
}
