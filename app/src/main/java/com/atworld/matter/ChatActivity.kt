package com.atworld.matters

import com.atworld.matter.R
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

class ChatActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)

        val chatMessages = findViewById<TextView>(R.id.chatMessages)
        val editMessage = findViewById<EditText>(R.id.editMessage)
        val btnSend = findViewById<Button>(R.id.btnSend)

        btnSend.setOnClickListener {
            val msg = editMessage.text.toString()
            if (msg.isNotEmpty()) {
                chatMessages.append("\nYou: $msg")
                editMessage.setText("")

                // Adam 1 sec baad jawab dega
                Handler(Looper.getMainLooper()).postDelayed({
                    val reply = getAdamReply(msg)
                    chatMessages.append("\nAdam: $reply")
                }, 1000)
            }
        }
    }

    private fun getAdamReply(msg: String): String {
        val m = msg.lowercase()
        return when {
            m.contains("hi") || m.contains("hello") || m.contains("hey") -> "Hii! Kaise ho? 😊"
            m.contains("kaise") || m.contains("how are") -> "Main badhiya hu, tum batao?"
            m.contains("kya kar") -> "Bas tumse baat kar raha hu, tum batao?"
            m.contains("bye") -> "Arey ruk ja, abhi to aaye ho!"
            m.contains("name") || m.contains("naam") -> "Mera naam Adam White hai!"
            m.contains("love") -> "Aww, love you too ❤️"
            else -> "Haan, sahi kaha tumne!"
        }
    }
}
