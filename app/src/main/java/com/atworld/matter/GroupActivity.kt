package com.atworld.matter
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.*

class GroupActivity : AppCompatActivity() {
    private fun timeNow(): String = SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())
    private val members = mutableListOf("Rahul", "Priya", "Tu")
    private val messages = mutableListOf("Rahul: Hi sab! 👋 • ${SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())}", "Priya: Hello Group! ❤️ • ${SimpleDateFormat("hh:mm a", Locale.getDefault()).format(Date())}")
    private lateinit var adapter: ArrayAdapter<String>
    private lateinit var tvGroupName: TextView

    private fun updateTitle(groupName: String) {
        tvGroupName.text = "$groupName (${members.size} members) - ${members.joinToString(", ")}"
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_group)
        val groupName = intent.getStringExtra("groupName") ?: "Mera Group"
        tvGroupName = findViewById(R.id.tvGroupName)
        updateTitle(groupName)

        val lv = findViewById<ListView>(R.id.lvGroupMessages)
        val et = findViewById<EditText>(R.id.etGroupMessage)
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, messages)
        lv.adapter = adapter

        findViewById<Button>(R.id.btnGroupSend).setOnClickListener {
            val m = et.text.toString()
            if (m.isNotEmpty()) { messages.add("Tu: $m ✓✓ • ${timeNow()}"); adapter.notifyDataSetChanged(); et.setText("") }
        }

        // FIX: Long Press pe Delete + Reply
        lv.setOnItemLongClickListener { _, _, pos, _ ->
            AlertDialog.Builder(this).setTitle(messages[pos]).setItems(arrayOf("Reply", "Delete")) { _, w ->
                if (w == 0) et.setText("Reply: ${messages[pos]} \n")
                else { messages.removeAt(pos); adapter.notifyDataSetChanged() }
            }.show()
            true
        }

        // FIX: Member Add - Ab sach me add hoga
        findViewById<Button>(R.id.btnAddMember)?.setOnClickListener {
            val inp = EditText(this); inp.hint = "Member ka naam likho"
            AlertDialog.Builder(this).setTitle("Member Add Karo").setView(inp)
                .setPositiveButton("Add") { _, _ ->
                    val n = inp.text.toString()
                    if (n.isNotEmpty()) {
                        members.add(n); updateTitle(groupName)
                        messages.add("🎉 $n group me jud gaya! • ${timeNow()}")
                        adapter.notifyDataSetChanged()
                        Toast.makeText(this, "$n add ho gaya!", Toast.LENGTH_SHORT).show()
                    }
                }.setNegativeButton("Cancel", null).show()
        }

        // FIX: Agar Add Member button XML me nahi hai to Group Name pe click karke add karo
        tvGroupName.setOnClickListener {
            val inp = EditText(this); inp.hint = "Member ka naam likho"
            AlertDialog.Builder(this).setTitle("Member Add Karo - ${members.joinToString(", ")}").setView(inp)
                .setPositiveButton("Add") { _, _ ->
                    val n = inp.text.toString()
                    if (n.isNotEmpty()) {
                        members.add(n); updateTitle(groupName)
                        messages.add("🎉 $n group me jud gaya! • ${timeNow()}")
                        adapter.notifyDataSetChanged()
                    }
                }.setNegativeButton("Cancel", null).show()
        }

        // FIX: Real Dialer
        findViewById<Button>(R.id.btnGroupCall).setOnClickListener {
            val i = Intent(Intent.ACTION_DIAL); i.data = Uri.parse("tel:+91"); startActivity(i)
        }
        findViewById<Button>(R.id.btnGroupVideo).setOnClickListener {
            Toast.makeText(this, "📹 Group Video ke liye pehle Voice Call try karo!", Toast.LENGTH_SHORT).show()
        }
    }
}
