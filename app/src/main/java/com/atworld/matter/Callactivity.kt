package com.atworld.matter
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class CallActivity : AppCompatActivity() {
    private var sec = 0
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var runnable: Runnable
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_call)
        val name = intent.getStringExtra("name") ?: "Adan"
        findViewById<TextView>(R.id.tvCallName).text = name
        findViewById<TextView>(R.id.tvCallStatus).text = "Connected - $name Online"
        val tvTimer = findViewById<TextView>(R.id.tvTimer)
        runnable = object : Runnable {
            override fun run() {
                sec++
                tvTimer.text = String.format("%02d:%02d", sec/60, sec%60)
                handler.postDelayed(this, 1000)
            }
        }
        handler.post(runnable)
        findViewById<Button>(R.id.btnMute).setOnClickListener { Toast.makeText(this, "Mute On/Off", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnSpeaker).setOnClickListener { Toast.makeText(this, "Speaker On/Off", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnEnd).setOnClickListener { handler.removeCallbacks(runnable); finish() }
    }
}
