"""PlayLock - local play-time lock for Windows."""
from __future__ import annotations

import time
import tkinter as tk
from tkinter import ttk, messagebox

BG = "#101722"
CARD = "#1b2636"
ACCENT = "#51d4a8"
TEXT = "#f4f7fb"
MUTED = "#a9b7c8"
WARN = "#ffb86b"


class PlayLock(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("PlayLock")
        self.geometry("500x500")
        self.resizable(False, False)
        self.configure(bg=BG)
        self.option_add("*Font", "Segoe UI 10")
        self.protocol("WM_DELETE_WINDOW", self.destroy)
        self.lock_window = None
        self.end_time = 0.0
        self.pin = ""
        self.remaining = tk.StringVar(value="00:00")
        self.lock_message = tk.StringVar()
        self.build_setup()

    def build_setup(self):
        root = tk.Frame(self, bg=BG, padx=42, pady=30)
        root.pack(fill="both", expand=True)
        tk.Label(root, text="PlayLock", font=("Segoe UI", 28, "bold"), bg=BG, fg=TEXT).pack(anchor="w")
        tk.Label(root, text="Keep playtime on schedule.", font=("Segoe UI", 12), bg=BG, fg=MUTED).pack(anchor="w", pady=(0, 25))
        card = tk.Frame(root, bg=CARD, padx=24, pady=20)
        card.pack(fill="x")
        tk.Label(card, text="LOCK SETTINGS", font=("Segoe UI", 9, "bold"), bg=CARD, fg=ACCENT).grid(row=0, column=0, columnspan=2, sticky="w", pady=(0, 16))
        tk.Label(card, text="Minutes", bg=CARD, fg=TEXT).grid(row=1, column=0, sticky="w")
        self.minutes = tk.StringVar(value="30")
        ttk.Spinbox(card, from_=1, to=480, textvariable=self.minutes, width=9, justify="center").grid(row=1, column=1, sticky="e")
        tk.Label(card, text="PIN", bg=CARD, fg=TEXT).grid(row=2, column=0, sticky="w", pady=(16, 0))
        self.pin_entry = ttk.Entry(card, show="•", width=16)
        self.pin_entry.grid(row=2, column=1, sticky="e", pady=(16, 0))
        tk.Label(card, text="Confirm PIN", bg=CARD, fg=TEXT).grid(row=3, column=0, sticky="w", pady=(12, 0))
        self.confirm_entry = ttk.Entry(card, show="•", width=16)
        self.confirm_entry.grid(row=3, column=1, sticky="e", pady=(12, 0))
        card.columnconfigure(0, weight=1)
        tk.Button(root, text="Start lock", command=self.start_lock, font=("Segoe UI", 12, "bold"), cursor="hand2", bg=ACCENT, fg="#07130f", activebackground="#71e2be", relief="flat", padx=18, pady=12).pack(fill="x", pady=(24, 14))
        tk.Label(root, text="The countdown can be ended early only with the PIN.\nNo data leaves this device.", justify="center", bg=BG, fg=MUTED).pack()

    def start_lock(self):
        try:
            minutes = int(self.minutes.get())
            if not 1 <= minutes <= 480:
                raise ValueError
        except ValueError:
            messagebox.showerror("PlayLock", "Enter a whole number from 1 to 480 minutes.", parent=self)
            return
        pin = self.pin_entry.get()
        if len(pin) < 4 or not pin.isdigit():
            messagebox.showerror("PlayLock", "Choose a PIN with at least 4 digits.", parent=self)
            return
        if pin != self.confirm_entry.get():
            messagebox.showerror("PlayLock", "The PIN entries do not match.", parent=self)
            return
        self.pin = pin
        self.end_time = time.monotonic() + minutes * 60
        self.withdraw()
        self.show_lock()

    def show_lock(self):
        lock = tk.Toplevel(self, bg=BG)
        self.lock_window = lock
        lock.attributes("-fullscreen", True)
        lock.attributes("-topmost", True)
        lock.protocol("WM_DELETE_WINDOW", self.ask_unlock)
        lock.bind("<Alt-F4>", lambda event: "break")
        lock.bind("<Escape>", lambda event: "break")
        panel = tk.Frame(lock, bg=CARD, padx=58, pady=46)
        panel.place(relx=.5, rely=.5, anchor="center")
        tk.Label(panel, text="PLAYLOCK", font=("Segoe UI", 12, "bold"), bg=CARD, fg=ACCENT).pack()
        tk.Label(panel, text="Time to take a break", font=("Segoe UI", 30, "bold"), bg=CARD, fg=TEXT).pack(pady=(16, 4))
        tk.Label(panel, text="Playtime resumes when the timer reaches zero.", bg=CARD, fg=MUTED).pack()
        tk.Label(panel, textvariable=self.remaining, font=("Consolas", 45, "bold"), bg=CARD, fg=TEXT).pack(pady=(30, 20))
        ttk.Separator(panel, orient="horizontal").pack(fill="x", pady=(0, 18))
        tk.Label(panel, textvariable=self.lock_message, bg=CARD, fg=WARN).pack(pady=(0, 8))
        tk.Button(panel, text="Parent unlock", command=self.ask_unlock, cursor="hand2", bg=CARD, fg=ACCENT, activebackground="#27374c", activeforeground=ACCENT, relief="flat", font=("Segoe UI", 10, "underline")).pack()
        self.tick()

    def tick(self):
        if self.lock_window is None or not self.lock_window.winfo_exists():
            return
        seconds = max(0, int(self.end_time - time.monotonic() + .999))
        self.remaining.set(f"{seconds // 60:02d}:{seconds % 60:02d}")
        if seconds <= 0:
            self.finish_lock("Playtime is available again.")
        else:
            self.after(250, self.tick)

    def ask_unlock(self):
        if self.lock_window is None:
            return
        dialog = tk.Toplevel(self.lock_window, bg=CARD)
        dialog.title("Parent unlock")
        dialog.transient(self.lock_window)
        dialog.grab_set()
        dialog.resizable(False, False)
        dialog.geometry("330x190")
        dialog.attributes("-topmost", True)
        tk.Label(dialog, text="Enter PIN to end lock", font=("Segoe UI", 13, "bold"), bg=CARD, fg=TEXT).pack(pady=(24, 12))
        entry = ttk.Entry(dialog, show="•", width=20, justify="center")
        entry.pack()
        entry.focus_set()
        def submit(event=None):
            if entry.get() == self.pin:
                dialog.destroy()
                self.finish_lock("Lock ended by parent.")
            else:
                entry.delete(0, "end")
                self.lock_message.set("That PIN is not correct.")
        tk.Button(dialog, text="Unlock", command=submit, bg=ACCENT, fg="#07130f", activebackground="#71e2be", relief="flat", padx=17, pady=7).pack(pady=17)
        dialog.bind("<Return>", submit)

    def finish_lock(self, message):
        if self.lock_window is not None and self.lock_window.winfo_exists():
            self.lock_window.destroy()
        self.lock_window = None
        self.deiconify()
        self.pin_entry.delete(0, "end")
        self.confirm_entry.delete(0, "end")
        self.lift()
        messagebox.showinfo("PlayLock", message, parent=self)


if __name__ == "__main__":
    PlayLock().mainloop()
