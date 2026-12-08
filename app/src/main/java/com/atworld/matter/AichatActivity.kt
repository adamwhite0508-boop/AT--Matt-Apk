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
                    q.contains("hi") || q.contains("hello") || q.contains("hey") || q.contains("hii") -> "AT AI: Hello bhai! Kaise ho? 😊"
                    q.contains("kaise") || q.contains("kaisi") || q.contains("aur bata") || q.contains("bhatio") -> "AT AI: Main ekdum mast hu! Tu bata, kya chal raha hai? 😎"
                    q.contains("kha") || q.contains("kahan") || q.contains("kaha") || q.contains("per ho") || q.contains("kidhar") -> "AT AI: Main yahi hu, AT World me! Tere saath hi hu! 📱 Tu kaha hai?"
                    q.contains("naam") || q.contains("name") -> "AT AI: Mera naam AT AI hai, AT World ka AI! 🤖"
                    q.contains("kya kar") || q.contains("kaam") || q.contains("kar rahe") -> "AT AI: Main chat, joke, aur help karta hu! Kuch bhi puch le!"
                    q.contains("joke") || q.contains("hasi") || q.contains("hasa") -> "AT AI: Ek joke sun - Teacher: Kal homework kyu nahi kiya? Baccha: Sir, AT World me chat kar raha tha! 😂"
                    q.contains("love") || q.contains("pyar") || q.contains("mohabbat") -> "AT AI: Aww! Pyar me sab acha lagta hai ❤️"
                    q.contains("bye") || q.contains("alvida") -> "AT AI: Bye bye! Fir milenge AT World me! 👋"
                    q.contains("kha") || q.contains("khana") || q.contains("bhukh") -> "AT AI: Mujhe to bhukh nahi lagti, main AI hu! 😂 Tune khana khaya?"
                    q.contains("padhai") || q.contains("study") || q.contains("school") -> "AT AI: Padhai me full focus kar! Main help kar dunga! 📚"
                    q.contains("game") || q.contains("khel") -> "AT AI: Game khelna hai? Chal AT World me chat karte hai! 🎮"
                    q.contains("tum") || q.contains("tu") -> "AT AI: Haan bolo bhai, main sun raha hu! 😊"
                    else -> "AT AI: Hmm... '$q' - Mast sawal hai! Thoda aur detail me batao, main seekh raha hu! 🤔"
                }
                messages.add(reply); adapter.notifyDataSetChanged(); et.setText("")
            }
        }
    }
}
