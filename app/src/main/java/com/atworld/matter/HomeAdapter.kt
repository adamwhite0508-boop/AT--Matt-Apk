package com.atworld.matter
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.recyclerview.widget.RecyclerView
class HomeAdapter(private val names: List<String>, private val onClick: (String) -> Unit) : RecyclerView.Adapter<HomeAdapter.H>() {
    class H(v: View) : RecyclerView.ViewHolder(v) { val tv: TextView = v.findViewById(R.id.tvHomeName) }
    override fun onCreateViewHolder(p: ViewGroup, t: Int): H {
        val v = LayoutInflater.from(p.context).inflate(R.layout.item_home, p, false)
        return H(v)
    }
    override fun onBindViewHolder(h: H, p: Int) {
        h.tv.text = names[p]
        h.itemView.setOnClickListener { onClick(names[p]) }
    }
    override fun getItemCount() = names.size
}
