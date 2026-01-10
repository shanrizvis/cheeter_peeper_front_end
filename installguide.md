# Installing Tesseract OCR on Windows & Linux

## Windows Installation
 
### Download Tesseract for Windows

- Go to the official UB Mannheim Tesseract download page: https://github.com/UB-Mannheim/tesseract/wiki
- Download the latest Windows installer (.exe)
- Run the installer  Note the installation directory, typically: C:\Program Files\Tesseract-OCR\

### Add Tesseract to the Global PATH

- On your pc go to "Edit the system variables"
- Click Environment Variables
- Under System variables, select Path → Edit.
- Click New, then add your Tesseract installation path, e.g.: C:\Program Files\Tesseract-OCR\

Confirm by clicking OK on all windows.



### Verify the Installation

Open a new Command Prompt and run:

``tesseract --version``

If the PATH is set correctly, Tesseract version information will appear.

## Linux Installation

Linux users can install Tesseract directly from the package manager.

```
sudo apt install tesseract-ocr
```
Verify the installation:
tesseract --version


You should now see your installed Tesseract version.


# Creating an exclusion folder
- Go to settings 
- Virus and threat protection
- Under Virus & threat protection settings, click Manage settings
- Exclusions
- Add you folder to the exclusions