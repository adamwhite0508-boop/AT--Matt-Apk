package com.atworld.matter
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity

class AiChatActivity : AppCompatActivity() {
    private val messages = mutableListOf("AT AI: Hi! Main AT AI hu 🤖 Kuch bhi pucho!")
    private lateinit var adapter: ArrayAdapter<String>
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_ai_chat)
        val lv = findViewById<ListView>(R.id.lvAiMessages)
        val et = findViewById<EditText>(R.id.etAiMessage)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter = adapter
        findViewById<Button>(R.id.btnAiSend).setOnClickListener {
            val q = et.text.toString().lowercase()
            if (q.isNotEmpty()) {
                messages.add("Tu: $q")
                val reply = when {
                    q.contains("hi") || q.contains("hello") || q.contains("hey") -> "AT AI: Hello bhai! Kaise ho? 😊"
                    q.contains("kaise") -> "AT AI: Main mast hu! Tu bata, kya chal raha hai?"
                    q.contains("naam") -> "AT AI: Mera naam AT AI hai, AT World ka AI!"
                    q.contains("kya kar") || q.contains("kaam") -> "AT AI: Main chat, joke, aur help karta hu! Kuch bhi puch le!"
                    q.contains("joke") || q.contains("hasi") -> "AT AI: Ek joke sun - Teacher: Kal homework kyu nahi kiya? Baccha: Sir, AT World me chat kar raha tha! 😂"
                    q.contains("love") || q.contains("pyar") -> "AT AI: Aww! Pyar me sab acha lagta hai ❤️"
                    q.contains("bye") -> "AT AI: Bye bye! Fir milenge AT World me! 👋"
                    q.contains("kahan") -> "AT AI: Main yahi hu, AT World me! Tere saath!"
                    else -> "AT AI: Hmm... '$q' - Mast sawal hai! Iske baare me aur batao, main seekh raha hu! 🤔"
                }
                messages.add(reply); adapter.notifyDataSetChanged(); et.setText("")
            }
        }
    }
}
