package com.atworld.matter

import android.content.Intent
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val rv = findViewById<RecyclerView>(R.id.rvChats)
        rv.layoutManager = LinearLayoutManager(this)

        val names = listOf(
            "My Profile",
            "Priya",
            "Adan",
            "Rahul",
            "Sneha",
            "AT AI",
            "Group Chat",
            "Status + Call"
        )

        rv.adapter = HomeAdapter(names) { name ->
            Toast.makeText(this, "Clicked: $name", Toast.LENGTH_SHORT).show()
            try {
                when {
                    name.contains("My Profile") -> startActivity(Intent(this, ProfileActivity::class.java))
                    name.contains("AT AI") -> startActivity(Intent(this, AiChatActivity::class.java))
                    name.contains("Group") -> startActivity(Intent(this, GroupActivity::class.java))
                    name.contains("Status") -> startActivity(Intent(this, StatusActivity::class.java))
                    else -> {
                        val i = Intent(this, ChatActivity::class.java)
                        i.putExtra("name", name)
                        startActivity(i)
                    }
                }
            } catch (e: Exception) {
                Toast.makeText(this, "Error: ${e.message}", Toast.LENGTH_LONG).show()
            }
        }

        findViewById<Button>(R.id.btnGroup)?.setOnClickListener {
            startActivity(Intent(this, GroupActivity::class.java))
        }
        findViewById<Button>(R.id.btnAi)?.setOnClickListener {
            startActivity(Intent(this, AiChatActivity::class.java))
        }
        findViewById<Button>(R.id.btnStatusMain)?.setOnClickListener {
            startActivity(Intent(this, StatusActivity::class.java))
        }
    }
}

// Adapter - Premium wala
class HomeAdapter(
    private val names: List<String>,
    private val onClick: (String) -> Unit
) : RecyclerView.Adapter<HomeAdapter.Holder>() {

    class Holder(v: View) : RecyclerView.ViewHolder(v) {
        val tvAvatar: TextView = v.findViewById(R.id.tvAvatar)
        val tvName: TextView = v.findViewById(R.id.tvName)
        val tvSub: TextView = v.findViewById(R.id.tvSub)
        val tvTime: TextView? = v.findViewById(R.id.tvTime)
    }

    // Har Avatar ka Alag Color
    private val colors = listOf("#25D366","#7C4DFF","#FF9800","#E91E63","#009688","#3F51B5","#0B6CB8","#FF5722")
    private val times = listOf("Now","10:45","09:30","Yesterday","11:20","Now","08:15","07:00")
    private val msgs = listOf("View your profile","Hey! kya kar rahe ho?","Ok bhai done 👍","Kal milte hai","Hii 😊","Ask anything...","Chat with everyone","Status & Calls")

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): Holder {
        val v = LayoutInflater.from(parent.context).inflate(R.layout.item_chat, parent, false)
        return Holder(v)
    }

    override fun onBindViewHolder(h: Holder, pos: Int) {
        val name = names[pos]
        h.tvName.text = name
        h.tvAvatar.text = name.firstOrNull()?.toString() ?: "A"
        h.tvSub.text = msgs.getOrElse(pos) { "Tap to chat" }
        h.tvTime?.text = times.getOrElse(pos) { "Now" }

        // Gol Avatar + Color
        val bg = GradientDrawable()
        bg.shape = GradientDrawable.OVAL
        bg.setColor(Color.parseColor(colors[pos % colors.size]))
        h.tvAvatar.background = bg

        h.itemView.setOnClickListener { onClick(name) }
    }

    override fun getItemCount() = names.size
}
