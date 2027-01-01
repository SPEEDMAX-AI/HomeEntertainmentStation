A="adb -s emulator-5554"
echo "--- colon value ---"
$A shell 'content insert --uri content://android.media.tv/watch_next_program --bind type:i:2 --bind title:s:a:b --bind package_name:s:com.google.android.youtube.tv --bind watch_next_type:i:1' 2>&1 | head -2
echo "--- escaped colon? ---"
$A shell 'content insert --uri content://android.media.tv/watch_next_program --bind type:i:2 --bind title:s:a\:b --bind package_name:s:com.google.android.youtube.tv --bind watch_next_type:i:1' 2>&1 | head -2
echo "--- two bind: type string? ---"
$A shell 'content insert --uri content://android.media.tv/watch_next_program --bind type:i:2 --bind title:s:PlainTitle --bind package_name:s:com.google.android.youtube.tv --bind watch_next_type:i:1' 2>&1 | head -2