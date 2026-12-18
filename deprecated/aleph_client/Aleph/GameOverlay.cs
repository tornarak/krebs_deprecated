using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Data;
using System.Drawing;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Aleph
{
    public partial class GameOverlay : Form
    {
        public struct RECT
        {
            public int left, top, right, bottom;
        }

        Color color = Color.FromArgb(127, 255, 0, 0);
        String lastError;
        bool error = false;
        public bool show_names = true;
        PlayerInfo? me;
        List<PlayerInfo> plrs = new List<PlayerInfo>();
        Thread size_thread;

        const string rblx_name = "Roblox";

        const uint transparent = 0x00000020;
        const uint layer = 0x0080000;

        private static IntPtr rblx_window;

        [DllImport("user32.dll", SetLastError = true)]
        public static extern IntPtr FindWindow(string lpClassName, string lpWindowName);

        [DllImport("user32.dll", EntryPoint = "GetWindowLong")]
        static extern IntPtr GetWindowLongPtr(IntPtr hWnd, int nIndex);

        [DllImport("user32.dll")]
        static extern bool SetCursorPos(int x, int y);

        // This helper static method is required because the 32-bit version of user32.dll does not contain this API
        // (on any versions of Windows), so linking the method will fail at run-time. The bridge dispatches the request
        // to the correct function (GetWindowLong in 32-bit mode and GetWindowLongPtr in 64-bit mode)
        public static IntPtr SetWindowLongPtr(HandleRef hWnd, int nIndex, IntPtr dwNewLong)
        {
            if (IntPtr.Size == 8)
                return SetWindowLongPtr64(hWnd, nIndex, dwNewLong);
            else
                return new IntPtr(SetWindowLong32(hWnd, nIndex, dwNewLong.ToInt32()));
        }

        [DllImport("user32.dll", EntryPoint = "SetWindowLong")]
        private static extern int SetWindowLong32(HandleRef hWnd, int nIndex, int dwNewLong);

        [DllImport("user32.dll", EntryPoint = "SetWindowLongPtr")]
        private static extern IntPtr SetWindowLongPtr64(HandleRef hWnd, int nIndex, IntPtr dwNewLong);

        [DllImport("user32.dll", SetLastError = true)]
        static extern bool GetWindowRect(IntPtr hwnd, out RECT lpRect);

        public GameOverlay()
        {
            InitializeComponent();
        }

        private void GameOverlay_Load(object sender, EventArgs e)
        {

            IntPtr my_long = GetWindowLongPtr(this.Handle, -20);
            IntPtr new_long = (IntPtr)((uint)my_long | transparent | layer);
            Console.WriteLine("{0:X} -> {1:X}", my_long, new_long);
            SetWindowLongPtr(new HandleRef(this, new_long), -20, new_long);

            var rblx_found = FindWindow(null, "Roblox");

            Console.WriteLine(rblx_found);

            if (rblx_found != null) {
                rblx_window = rblx_found;

                this.size_thread = new Thread(new ThreadStart(SizeLoop));
                this.size_thread.Start();
            } else {
                throw new Exception();
            }
        }

        public void setError(String msg)
        {
            this.lastError = msg;
            this.error = true;
        }

        public void liftError()
        {
            this.error = false;
        }

        public void setColor(Color c)
        {
            this.color = c;
        }

        public void drawPlayers(PlayerInfo me, List<PlayerInfo> plrs)
        {
            this.me = me;
            this.plrs = plrs;
            this.liftError();
            this.Refresh();
        }

        private delegate void RectSetter(RECT dim);

        private void setRect(RECT dim) {
 //         Console.WriteLine("{0} {1} {2} {3}", dim.left, dim.right, dim.top, dim.bottom);
            this.Left = dim.left;
            this.Top = dim.top;
            this.Size = new Size(dim.right - dim.left, dim.bottom - dim.top);
        }

        private void SizeLoop()
        {
            while (true) {
                RECT dim = new RECT();
                GetWindowRect(rblx_window, out dim);

                this.Invoke(new RectSetter(setRect), new object[] { dim });         

                Thread.Sleep(100);
            }
        }

        private void GameOverlay_Paint(object sender, PaintEventArgs e)
        {
            bool locked_on = false;
            if (System.Windows.Input.Keyboard.IsKeyDown(System.Windows.Input.Key.F))
            {
                locked_on = !locked_on;
            }

            Graphics g = e.Graphics;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
            Pen myPen = new Pen(this.color, 5);
            Brush datBrush = new SolidBrush(this.color);
            Font myFont = new Font("Segoe UI", 11.0f, FontStyle.Bold);

            foreach (PlayerInfo p in this.plrs)
            {
                float dist = 100f;
                if(me.HasValue)
                {
                    dist = me.Value.position.distance(p.position);
                }

                float square_size = (uint)Math.Min(100000.0f / (dist * dist), 2);

                if (p.center.HasValue)
                {
                    var center = p.center.Value;

                    if (p.polygon != null && p.polygon.Length > 0)
                    {
                        var points = p.polygon.Select(screen_point => new Point(screen_point.x, screen_point.y)).ToArray();

                        g.DrawPolygon(myPen, points);
                        if(this.show_names) g.DrawString(String.Format("{0}\n{1:F0}", p.name, dist), myFont, datBrush, center.x, center.y + 10);
                    }
                }
            }
            
            if (locked_on)
            {
                var cursor_pos = new ScreenCoords(this.Left - Cursor.Position.X, this.Right - Cursor.Position.Y);
                Console.WriteLine("{0} {1}", cursor_pos.x, cursor_pos.y);

                var nearest = plrs.Where(plr => plr.center.HasValue)
                    .OrderBy(plr => plr.center.Value.distance(cursor_pos))
                    .ToArray();


                if(nearest.Length > 0)
                {
                    Console.WriteLine("{0}: {1},{2}", nearest[0].name, nearest[0].center.Value.x, nearest[0].center.Value.y);
                    SetCursorPos(this.Left + nearest[0].center.Value.x + 10, this.Top + nearest[0].center.Value.y + 24);
                }
            }
        }
    }
}
