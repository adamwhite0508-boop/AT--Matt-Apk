package com.atworld.matter

import android.content.Intent
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.Editable
import android.text.TextWatcher
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.PopupMenu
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
            "★ AT AI",
            "Priya",
            "Adan",
            "Rahul",
            "Sneha",
            "Group Chat",
            "Status + Call"
        )

        val adapter = HomeAdapter(names) { name ->
            try {
                when {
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
        rv.adapter = adapter

        val etSearch = findViewById<EditText>(R.id.etSearch)
        findViewById<TextView>(R.id.btnSearch)?.setOnClickListener {
            if (etSearch.visibility == View.VISIBLE) {
                etSearch.visibility = View.GONE
                etSearch.setText("")
                adapter.filter("")
            } else {
                etSearch.visibility = View.VISIBLE
                etSearch.requestFocus()
            }
        }

        findViewById<TextView>(R.id.btnMenu)?.setOnClickListener { view ->
            val menu = PopupMenu(this, view)
            menu.menu.add("👤 My Profile")
            menu.menu.add("👥 Group Chat")
            menu.menu.add("📞 Status + Call")
            menu.menu.add("⚙️ Settings")
            menu.setOnMenuItemClickListener { item ->
                try {
                    when {
                        item.title?.contains("Profile") == true -> startActivity(Intent(this, ProfileActivity::class.java))
                        item.title?.contains("Group") == true -> startActivity(Intent(this, GroupActivity::class.java))
                        item.title?.contains("Status") == true -> startActivity(Intent(this, StatusActivity::class.java))
                        else -> startActivity(Intent(this, SettingsActivity::class.java))
                    }
                } catch (e: Exception) {
                    Toast.makeText(this, "Error: ${e.message}", Toast.LENGTH_LONG).show()
                }
                true
            }
            menu.show()
        }

        etSearch.addTextChangedListener(object : TextWatcher {
            override fun afterTextChanged(s: Editable?) { adapter.filter(s.toString()) }
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
        })
    }
}

class HomeAdapter(
    private val allNames: List<String>,
    private val onClick: (String) -> Unit
) : RecyclerView.Adapter<HomeAdapter.Holder>() {

    private var names: List<String> = allNames

    fun filter(q: String) {
        names = if (q.isBlank()) allNames else allNames.filter { it.contains(q, true) }
        notifyDataSetChanged()
    }

    class Holder(v: View) : RecyclerView.ViewHolder(v) {
        val tvAvatar: TextView = v.findViewById(R.id.tvAvatar)
        val tvName: TextView = v.findViewById(R.id.tvName)
        val tvSub: TextView = v.findViewById(R.id.tvSub)
        val tvTime: TextView? = v.findViewById(R.id.tvTime)
    }

    private val colors = mapOf(
        "★ AT AI" to "#7C4DFF", "Priya" to "#E91E63",
        "Adan" to "#FF9800", "Rahul" to "#009688", "Sneha" to "#3F51B5",
        "Group Chat" to "#0B6CB8", "Status + Call" to "#FF5722"
    )
    private val times = mapOf(
        "★ AT AI" to "Now", "Priya" to "10:45",
        "Adan" to "09:30", "Rahul" to "Yesterday", "Sneha" to "11:20",
        "Group Chat" to "08:15", "Status + Call" to "07:00"
    )
    private val msgs = mapOf(
        "★ AT AI" to "Ask anything...",
        "Priya" to "Hey! kya kar rahe ho?", "Adan" to "Ok bhai done 👍",
        "Rahul" to "Kal milte hai", "Sneha" to "Hii 😊",
        "Group Chat" to "Chat with everyone", "Status + Call" to "Status & Calls"
    )

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): Holder {
        val v = LayoutInflater.from(parent.context).inflate(R.layout.item_chat, parent, false)
        return Holder(v)
    }

    override fun onBindViewHolder(h: Holder, pos: Int) {
        val name = names[pos]
        h.tvName.text = name
        h.tvAvatar.text = if (name.contains("AT AI")) "🤖" else name.firstOrNull()?.toString() ?: "A"
        h.tvSub.text = msgs[name] ?: "Tap to chat"
        h.tvTime?.text = times[name] ?: "Now"
        val bg = GradientDrawable()
        bg.shape = GradientDrawable.OVAL
        bg.setColor(Color.parseColor(colors[name] ?: "#0B6CB8"))
        h.tvAvatar.background = bg
        h.itemView.setOnClickListener { onClick(name) }
    }

    override fun getItemCount() = names.size
}
