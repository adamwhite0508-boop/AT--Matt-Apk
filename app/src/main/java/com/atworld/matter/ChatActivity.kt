package com.atworld.matter

import android.graphics.Color
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView

class ChatActivity : AppCompatActivity() {

    private lateinit var chatLayout: LinearLayout
    private lateinit var rvMessages: RecyclerView
    private lateinit var etMessage: EditText
    private lateinit var btnSend: Button
    private lateinit var btnColor: Button
    private lateinit var tvName: TextView

    private val messages = mutableListOf("Hi!", "Kaisa hai?")
    private lateinit var adapter: ArrayAdapter<String>

    // Tere 5 Colour - Bina Black ke
    private val colors = mapOf(
        "White" to "#FFFFFF",
        "Light Blue" to "#D6EAF8",
        "Light Green" to "#D5F5E3",
        "Light Pink" to "#FADBD8",
        "Light Purple" to "#E8DAEF"
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_chat)

        chatLayout = findViewById(R.id.chatLayout)
        rvMessages = findViewById(R.id.rvMessages)
        etMessage = findViewById(R.id.etMessage)
        btnSend = findViewById(R.id.btnSend)
        btnColor = findViewById(R.id.btnColor)
        tvName = findViewById(R.id.tvName)

        tvName.text = intent.getStringExtra("name") ?: "Priya"

        // Pehle se chuna hua colour lagao
        val prefs = getSharedPreferences("ATWorld", MODE_PRIVATE)
        val savedColor = prefs.getString("bgColor", "#FFFFFF") ?: "#FFFFFF"
        chatLayout.setBackgroundColor(Color.parseColor(savedColor))

        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        rvMessages.layoutManager = LinearLayoutManager(this)
        rvMessages.adapter = adapter

        btnSend.setOnClickListener {
            val msg = etMessage.text.toString()
            if (msg.isNotEmpty()) {
                messages.add(msg)
                adapter.notifyDataSetChanged()
                rvMessages.scrollToPosition(messages.size - 1)
                etMessage.setText("")
            }
        }

        btnColor.setOnClickListener {
            showColorDialog()
        }
    }

    private fun showColorDialog() {
        val names = colors.keys.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle("Background Colour Chuno")
            .setItems(names) { _, which ->
                val colorCode = colors[names[which]] ?: "#FFFFFF"
                chatLayout.setBackgroundColor(Color.parseColor(colorCode))
                // Yaad rakho - dobara khologe to wahi colour
                getSharedPreferences("ATWorld", MODE_PRIVATE)
                    .edit().putString("bgColor", colorCode).apply()
                Toast.makeText(this, "${names[which]} lag gaya!", Toast.LENGTH_SHORT).show()
            }
            .show()
    }
}
