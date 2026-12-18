using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;

namespace Aleph
{
    public struct RblxVector3
    {
        public float x, y, z;

        public float distance(RblxVector3 other)
        {
            return (float)Math.Sqrt(Math.Pow(this.x - other.x, 2) + Math.Pow(this.y - other.y, 2) + Math.Pow(this.z - other.z, 2));
        }
    }

    public struct ScreenCoords
    {
        public int x, y;

        public ScreenCoords(int x, int y)
        {
            this.x = x;
            this.y = y;
        }

        public float distance(ScreenCoords other)
        {
            return (float)Math.Sqrt(Math.Pow(this.x - other.x, 2) + Math.Pow(this.y - other.y, 2));
        }
    }

    public struct PlayerInfo
    {
        public string name;
        public uint plr_addr;
        public RblxVector3 position;
        public ScreenCoords? center;
        public ScreenCoords[] polygon;
    }
}
