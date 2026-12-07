package com.atworld.matter
import android.os.Bundle
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class VideoCallActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_video_call)
        val name = intent.getStringExtra("name") ?: "Adan"
        findViewById<TextView>(R.id.tvVideoName).text = "📹 Video Call - $name"
        findViewById<Button>(R.id.btnVideoMute).setOnClickListener { Toast.makeText(this, "Camera On/Off", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnVideoMic).setOnClickListener { Toast.makeText(this, "Mic On/Off", Toast.LENGTH_SHORT).show() }
        findViewById<Button>(R.id.btnVideoEnd).setOnClickListener { finish() }
    }
}
