package com.atworld.matter

import android.graphics.Color
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

class ChatActivity : AppCompatActivity() {

    private lateinit var chatLayout: LinearLayout
    private lateinit var rvMessages: ListView
    private lateinit var etMessage: EditText
    private lateinit var btnSend: Button
    private lateinit var btnColor: Button
    private lateinit var tvName: TextView
    private lateinit var tvStatus: TextView
    private var isBlocked = false

    private val messages = mutableListOf("Hi! ✓✓", "Kaisa hai? ✓✓")
    private lateinit var adapter: BaseAdapter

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
        tvStatus = findViewById(R.id.tvStatus)

        tvName.text = intent.getStringExtra("name") ?: "Priya"
        tvStatus.text = "Online" // 2. Online Status

        val prefs = getSharedPreferences("ATWorld", MODE_PRIVATE)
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

        // 3. Delete - Long Press
        rvMessages.setOnItemLongClickListener { _, _, pos, _ ->
            AlertDialog.Builder(this).setTitle("Delete karein?")
                .setPositiveButton("Delete") { _, _ ->
                    messages.removeAt(pos); adapter.notifyDataSetChanged()
                    Toast.makeText(this, "Deleted", Toast.LENGTH_SHORT).show()
                }
                .setNegativeButton("Cancel", null).show()
            true
        }

        btnSend.setOnClickListener {
            if (isBlocked) { Toast.makeText(this, "Blocked hai!", Toast.LENGTH_SHORT).show(); return@setOnClickListener }
            val msg = etMessage.text.toString()
            if (msg.isNotEmpty()) {
                messages.add("$msg ✓✓") // 1. Double Tick
                adapter.notifyDataSetChanged(); etMessage.setText("")
            }
        }

        // 4. Emoji
        val emojis = listOf(R.id.emoji1 to "😂", R.id.emoji2 to "❤️", R.id.emoji3 to "🔥", R.id.emoji4 to "👍", R.id.emoji5 to "🙏")
        for ((id, em) in emojis) findViewById<Button>(id).setOnClickListener { etMessage.append(em) }

        // 5. Profile Photo - Click pe change ka message
        findViewById<ImageView>(R.id.imgProfile).setOnClickListener {
            Toast.makeText(this, "Profile Photo - Gallery se chunenge (Next Step)", Toast.LENGTH_SHORT).show()
        }

        // 6. Status
        findViewById<Button>(R.id.btnStatus).setOnClickListener {
            AlertDialog.Builder(this).setTitle("Status").setMessage("Priya: Mera naya Status! ❤️\n\n24 ghante me gayab ho jayega.").setPositiveButton("OK", null).show()
        }

        // 7. Photo Bhejna
        findViewById<Button>(R.id.btnPhoto).setOnClickListener {
            messages.add("📷 Photo bheji gayi ✓✓"); adapter.notifyDataSetChanged()
            Toast.makeText(this, "Photo bheji!", Toast.LENGTH_SHORT).show()
        }

        // 8. Voice Message
        findViewById<Button>(R.id.btnVoice).setOnClickListener {
            messages.add("🎤 Voice Message (0:12) ✓✓"); adapter.notifyDataSetChanged()
            Toast.makeText(this, "Voice bheja!", Toast.LENGTH_SHORT).show()
        }

        // 9. Search
        findViewById<Button>(R.id.btnSearch).setOnClickListener {
            val input = EditText(this)
            AlertDialog.Builder(this).setTitle("Search Message").setView(input)
                .setPositiveButton("Search") { _, _ ->
                    val q = input.text.toString()
                    val found = messages.filter { it.contains(q, true) }
                    Toast.makeText(this, if (found.isNotEmpty()) "Mila: ${found[0]}" else "Nahi mila", Toast.LENGTH_LONG).show()
                }.show()
        }

        // 10. Block / Report
        findViewById<Button>(R.id.btnBlock).setOnClickListener {
            isBlocked = !isBlocked
            Toast.makeText(this, if (isBlocked) "Blocked! Ab message nahi jayega" else "Unblocked!", Toast.LENGTH_SHORT).show()
            tvStatus.text = if (isBlocked) "Blocked" else "Online"
        }

        btnColor.setOnClickListener {
            val names = colors.keys.toTypedArray()
            AlertDialog.Builder(this).setTitle("Background Colour Chuno")
                .setItems(names) { _, which ->
                    val c = colors[names[which]] ?: "#FFFFFF"
                    chatLayout.setBackgroundColor(Color.parseColor(c))
                    prefs.edit().putString("bgColor", c).apply()
                }.show()
        }
    }
}
