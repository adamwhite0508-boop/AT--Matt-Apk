package com.atworld.matter

import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.recyclerview.widget.RecyclerView

data class ChatMsg(val text: String, val isMine: Boolean, val time: String)

class ChatAdapter(private val list: MutableList<ChatMsg>) : RecyclerView.Adapter<ChatAdapter.Holder>() {
    class Holder(v: View) : RecyclerView.ViewHolder(v) {
        val tvMsg: TextView = v.findViewById(R.id.tvMsg)
        val tvTime: TextView = v.findViewById(R.id.tvTime)
    }
    override fun getItemViewType(p: Int) = if (list[p].isMine) 1 else 0
    override fun onCreateViewHolder(parent: ViewGroup, type: Int): Holder {
        val layout = if (type == 1) R.layout.item_msg_mine else R.layout.item_msg_other
        val v = LayoutInflater.from(parent.context).inflate(layout, parent, false)
        return Holder(v)
    }
    override fun onBindViewHolder(h: Holder, p: Int) {
        h.tvMsg.text = list[p].text
        h.tvTime.text = list[p].time + if (list[p].isMine) " ✓✓" else ""
    }
    override fun getItemCount() = list.size
    fun add(msg: ChatMsg) { list.add(msg); notifyItemInserted(list.size - 1) }
}
