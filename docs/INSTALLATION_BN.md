# ইনস্টল গাইড (বাংলা)

The Bangla version of the [installation page](INSTALLATION.md).

**এটি 0.9.0 beta। এটি আপনার আসল ফাইল সরাতে পারে, আর মানুষের নিজের কম্পিউটারে পরীক্ষা এখনো হয়নি।** জরুরি ফাইলের backup রাখুন। ফাইল সরানোর সময় Recycle Bin বা Trash-ই বেছে রাখুন, তাহলে ফাইল ফেরত আনা যাবে। ঝুঁকি ছাড়া দেখতে চাইলে বানানো ফাইলের [practice version](phase-6/TRY_IT.md) ব্যবহার করুন।

## কোন ফাইলটি নামাবেন

| আপনার কম্পিউটার | ডাউনলোড |
|---|---|
| Windows 11 | [**PhClean-Setup-Windows-x64.exe**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-x64.exe) |
| Windows 11, ARM চিপ (যেমন Snapdragon) | [**PhClean-Setup-Windows-ARM64.exe**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-ARM64.exe) |
| Windows, ইনস্টল ছাড়া | [PhClean-Portable-Windows-x64.zip](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-x64.zip), [PhClean-Portable-Windows-ARM64.zip](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-ARM64.zip) |
| Mac, macOS 15 বা নতুন, Apple বা Intel চিপ | [**PhClean-macOS.dmg**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-macOS.dmg) |
| Ubuntu 24.04 বা 26.04 | [**PhClean-Linux-amd64.deb**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-amd64.deb) |
| Fedora | [**PhClean-Linux-x86_64.rpm**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.rpm) |
| Linux, ইনস্টল ছাড়া | [**PhClean-Linux-x86_64.AppImage**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.AppImage) |

শুধু এই repository-র [releases পাতা](https://github.com/jahidmunshi99/PhClean/releases) থেকে নামান।

## Windows

1. **PhClean-Setup-Windows-x64.exe** নামিয়ে খুলুন।
2. নীল বাক্সে **"Windows protected your PC"** লেখা এলে **More info**, তারপর **Run anyway** চাপুন।
3. ইনস্টল শেষ করুন। PhClean এখন Start menu-তে আছে। Administrator লাগে না।

**Smart App Control** চালু থাকলে Windows 11 PhClean আটকে দেবে, আর একটি অ্যাপের জন্য ছাড় দেওয়ার উপায় নেই। শুধু PhClean-এর জন্য এই সুরক্ষা বন্ধ না করার পরামর্শ দিই।

## Mac

1. **PhClean-macOS.dmg** নামিয়ে খুলুন, আর **PhClean**-কে **Applications**-এ টেনে আনুন।
2. PhClean খুলুন। macOS বলবে অ্যাপটি যাচাই করা যায়নি। **Done** চাপুন, Trash নয়।
3. **System Settings, Privacy & Security** খুলে নিচে নামুন, **Open Anyway** চাপুন, তারপর password দিন।
4. PhClean খুলবে। এটি একবারই করতে হয়।

## Linux

```text
sudo apt install ./PhClean-Linux-amd64.deb      Ubuntu
sudo dnf install ./PhClean-Linux-x86_64.rpm     Fedora
```

AppImage-এর ক্ষেত্রে ফাইলের properties-এ চালানোর অনুমতি দিয়ে খুলুন।

## এই সতর্কতা কেন আসে

অ্যাপ সই করার certificate-এর জন্য প্রতি বছর টাকা লাগে, আর PhClean-এর সেই signature নেই। সব ফাইল এই repository-র code থেকে GitHub-এ সবার সামনে তৈরি হয়। Release-এর `SHA256SUMS` ফাইলের সঙ্গে আপনার ফাইল [মিলিয়ে দেখতে পারেন](INSTALLATION.md#check-your-download)।

## নতুন version ও মুছে ফেলা

PhClean নিজে থেকে নতুন version খোঁজে না, কারণ এটি কখনো internet-এ যুক্ত হয় না। **Settings, About, New versions** চাপলে releases পাতা খুলবে। নতুন version আগেরটির ওপর ইনস্টল করুন। সেটিংস ও history থেকে যাবে।

মুছে ফেলার আগে দরকারি ফাইল **History** থেকে ফেরত আনুন। তারপর অন্য অ্যাপের মতোই uninstall করুন।

## সমস্যা হলে

ফাইল হারিয়েছে মনে হলে Recycle Bin বা Trash খালি করবেন না। PhClean-এর **History** খুলে **Put everything back** চাপুন। অন্য সমস্যা [এখানে জানান](https://github.com/jahidmunshi99/PhClean/issues)।
