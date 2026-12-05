package com.atworld.matters

import com.atworld.matter.R
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class ChatActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)

        val chatContainer = findViewById<LinearLayout>(R.id.chatContainer)
        val chatScroll = findViewById<ScrollView>(R.id.chatScroll)
        val editMessage = findViewById<EditText>(R.id.editMessage)
        val btnSend = findViewById<Button>(R.id.btnSend)

        fun getTime(): String {
            return SimpleDateFormat("h:mm a", Locale.getDefault()).format(Date())
        }

        fun addBubble(text: String, isMe: Boolean) {
            val bubbleLayout = LinearLayout(this)
            bubbleLayout.orientation = LinearLayout.VERTICAL
            bubbleLayout.setPadding(24, 14, 24, 10)

            val params = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
            params.setMargins(0, 6, 0, 6)
            if (isMe) {
                params.gravity = Gravity.END
                bubbleLayout.setBackgroundResource(R.drawable.bubble_green)
            } else {
                params.gravity = Gravity.START
                bubbleLayout.setBackgroundResource(R.drawable.bubble_white)
            }
            bubbleLayout.layoutParams = params

            val msgTv = TextView(this)
            msgTv.text = text
            msgTv.textSize = 16f
            msgTv.setTextColor(android.graphics.Color.BLACK)

            val timeTv = TextView(this)
            timeTv.text = getTime()
            timeTv.textSize = 11f
            timeTv.setTextColor(android.graphics.Color.parseColor("#667781"))
            timeTv.gravity = Gravity.END
            timeTv.setPadding(0, 6, 0, 0)

            bubbleLayout.addView(msgTv)
            bubbleLayout.addView(timeTv)
            chatContainer.addView(bubbleLayout)
            chatScroll.post { chatScroll.fullScroll(ScrollView.FOCUS_DOWN) }
        }

        // Pehla message - Screenshot jaisa
        addBubble("Hey, I am Adam. How can I help you?", false)

        btnSend.setOnClickListener {
            val msg = editMessage.text.toString()
            if (msg.isNotEmpty()) {
                addBubble(msg, true)
                editMessage.setText("")
                Handler(Looper.getMainLooper()).postDelayed({
                    addBubble(getAdamReply(msg), false)
                }, 1000)
            }
        }
    }

    private fun getAdamReply(msg: String): String {
        val m = msg.lowercase()
        return when {
            m.contains("hi") || m.contains("hello") || m.contains("hey") -> "Hii! Kaise ho? 😊"
            m.contains("kaise") -> "Main badhiya hu, tum batao?"
            m.contains("image") -> "Haan, batao kaisi image banani hai?"
            m.contains("kya kar") -> "Bas tumse baat kar raha hu!"
            m.contains("bye") -> "Arey ruk ja, abhi to aaye ho!"
            m.contains("love") -> "Aww, love you too ❤️"
            else -> "Haan, sahi kaha tumne!"
        }
    }
}
