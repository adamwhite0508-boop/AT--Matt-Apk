package com.atworld.matter

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class LoginActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_login)

        val etPhone = findViewById<EditText>(R.id.etPhone)
        val btnNext = findViewById<Button>(R.id.btnNext)

        btnNext.setOnClickListener {
            val phone = etPhone.text.toString()
            if (phone.length == 10) {
                val i = Intent(this, OtpActivity::class.java)
                i.putExtra("phone", phone)
                startActivity(i)
            } else {
                Toast.makeText(this, "10 digit number daalo", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
