package com.atworld.matter
import android.content.Intent
import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity
class LoginActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_login)
        val etPhone = findViewById<EditText>(R.id.etPhone)
        val etOtp = findViewById<EditText>(R.id.etOtp)
        val btnLogin = findViewById<Button>(R.id.btnLogin)
        btnLogin.setOnClickListener {
            if(etOtp.text.toString()=="1234"){
                val i = Intent(this, MainActivity::class.java)
                i.putExtra("phone", etPhone.text.toString())
                startActivity(i); finish()
            } else Toast.makeText(this,"Wrong OTP, 1234 dalo",Toast.LENGTH_SHORT).show()
        }
    }
}
