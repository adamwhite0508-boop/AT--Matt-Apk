package com.atworld.matter
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.*
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate

class ProfileActivity : AppCompatActivity() {
    private lateinit var ivDP: ImageView
    private val pickDP = registerForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri != null) {
            ivDP.imageTintList = null; ivDP.setColorFilter(null)
            ivDP.setImageURI(uri); ivDP.scaleType = ImageView.ScaleType.CENTER_CROP
            getSharedPreferences("AT", MODE_PRIVATE).edit().putString("dp", uri.toString()).apply()
            Toast.makeText(this, "DP lag gayi! 📸", Toast.LENGTH_SHORT).show()
        }
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_profile)
        ivDP = findViewById(R.id.ivDP)
        val prefs = getSharedPreferences("AT", MODE_PRIVATE)
        val savedDp = prefs.getString("dp", null)
        if (savedDp != null) { ivDP.imageTintList = null; ivDP.setImageURI(Uri.parse(savedDp)); ivDP.scaleType = ImageView.ScaleType.CENTER_CROP }
        val etName = findViewById<EditText>(R.id.etName)
        val etBio = findViewById<EditText>(R.id.etBio)
        etName.setText(prefs.getString("name", ""))
        etBio?.setText(prefs.getString("bio", ""))
        findViewById<Button>(R.id.btnDone).setOnClickListener {
            val name = etName.text.toString()
            if (name.isNotEmpty()) {
                prefs.edit().putString("name", name).putString("bio", etBio?.text.toString()).apply()
                startActivity(Intent(this, MainActivity::class.java)); finish()
            } else Toast.makeText(this, "Naam daalo bhai", Toast.LENGTH_SHORT).show()
        }
        findViewById<Button>(R.id.btnDP)?.setOnClickListener { pickDP.launch("image/*") }
        val sw = findViewById<Switch>(R.id.switchDark)
        sw?.isChecked = prefs.getBoolean("dark", false)
        sw?.setOnCheckedChangeListener { _, isOn ->
            prefs.edit().putBoolean("dark", isOn).apply()
            AppCompatDelegate.setDefaultNightMode(if (isOn) AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO)
        }
    }
}
