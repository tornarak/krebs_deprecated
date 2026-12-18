using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Data;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Net;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Web;
using System.Windows.Forms;

namespace Aleph
{
    public partial class AlephUI : Form
    {
        GameOverlay overlay = new GameOverlay();
        Thread httpThread;
        PlayerInfo? me;
        List<PlayerInfo> other_players = new List<PlayerInfo>();

        public AlephUI()
        {
            InitializeComponent();
        }

        private void getInfoFromHttp()
        {
            var listener = new HttpListener();
            listener.Prefixes.Add("http://localhost:6969/");
            listener.Start();
            while (true) {
                try
                {
                    var context = listener.GetContext();
                    var request = context.Request;
                    var response = context.Response;

                    if (request.HttpMethod == "POST")
                    {
                        var stream_reader = new StreamReader(request.InputStream, request.ContentEncoding);
                        string req_data = stream_reader.ReadToEnd();

                        JObject yeet = JObject.Parse(req_data);
                        JToken err_msg;
                        var is_error = yeet.TryGetValue("error", out err_msg);

                        if (is_error)
                        {
                            this.Invoke(new ErrorInformer(passError), new object[] { err_msg.ToString() });
                            continue;
                        }

                        IList<JToken> other_players_list = yeet["other_players"].ToList();

                        var my_player = yeet["local_player"].ToObject<PlayerInfo>();
                        var new_players_list = new List<PlayerInfo>();
                        foreach (JToken player in other_players_list)
                        {
                            var plr = player.ToObject<PlayerInfo>();
                            new_players_list.Add(plr);
                        }

                        this.Invoke(new PlayerInformer(SetPlayers), new object[] { my_player, new_players_list });

                        response.ContentLength64 = 0;
                        response.StatusCode = 200;
                        response.OutputStream.Close();
                    }
                    else
                    {
                        Console.WriteLine("Unsupported HTTP Method");
                    }
                }
                catch
                {
                    Console.WriteLine("error");
                }
            }
        }

        public Color GetColor()
        {
            return Color.FromArgb((int)this.alpha.Value, (int)this.red.Value, (int)this.green.Value, (int)this.blue.Value);
        } 

        private delegate void PlayerInformer(PlayerInfo local_player, List<PlayerInfo> players);
        private delegate void ErrorInformer(String error);

        private void SetPlayers(PlayerInfo me, List<PlayerInfo> players)
        {
            this.me = me;
            this.other_players = players;
            this.overlay.drawPlayers(me, players.FindAll((PlayerInfo p_info) => p_info.center != null));
        }

        private void passError(String error)
        {
            this.overlay.setError(error);
        }

        private void Form1_Load(object sender, EventArgs e)
        {
            this.httpThread = new Thread(new ThreadStart(getInfoFromHttp));
            this.httpThread.Start();
        }

        private void checkBox1_CheckedChanged(object sender, EventArgs e)
        {
            if (this.checkBox1.Checked) {
                overlay.Show();
            } else {
                overlay.Hide();
            }
        }

        private void red_ValueChanged(object sender, EventArgs e)
        {
            this.overlay.setColor(this.GetColor());
        }

        private void green_ValueChanged(object sender, EventArgs e)
        {
            this.overlay.setColor(this.GetColor());
        }

        private void blue_ValueChanged(object sender, EventArgs e)
        {
            this.overlay.setColor(this.GetColor());
        }

        private void alpha_ValueChanged(object sender, EventArgs e)
        {
            this.overlay.setColor(this.GetColor());
        }

        private void showNames_CheckedChanged(object sender, EventArgs e)
        {
            this.overlay.show_names = this.showNames.Checked;
        }

        private void AlephUI_KeyPress(object sender, KeyPressEventArgs e)
        {
            switch (e.KeyChar) {
                case 'n':
                    this.showNames.Checked = !this.showNames.Checked;
                break;
            }
        }
    }
}
