using System.Net;
using System.Net.Sockets;
using System.Text;

namespace LibreHardwareMonitorWrapper;

public enum Command
{
    GetHardware = 0,
    SetAuto = 1,
    SetValue = 2,
    GetValue = 3,
    Shutdown = 4,
    Update = 5
}

public class Server
{
    private const string Address = "127.0.0.1";
    private const string Check = "fan-control-check";
    private const string CheckResponse = "fan-control-ok";
    private readonly Socket _client;
    private readonly byte[] _buffer = new byte[4];

    public Server(int port)
    {
        _client = Connect(port);
    }

    public void WaitAndHandleCommands(HardwareManager hardwareManager, CancellationTokenSource updateCts)
    {
        var isUpdateRunning = false;
        while (true)
        {
            var res = block_read();

            var command = (Command)res;

            int value;
            int index;
            switch (command)
            {
                case Command.GetHardware:
                    var hardwareListInJson = hardwareManager.HardwareListToJson();
                    var hardwareListInBytes = Encoding.UTF8.GetBytes(hardwareListInJson);
                    Logger.Debug("Sending hardware");
                    block_send(hardwareListInBytes);
                    Logger.Debug("Hardware send");
                    break;
                case Command.SetAuto:
                    index = block_read();
                    hardwareManager.SetAuto(index);
                    break;
                case Command.SetValue:
                    index = block_read();
                    value = block_read();
                    hardwareManager.SetValue(index, value);
                    break;
                case Command.GetValue:
                    index = block_read();
                    value = hardwareManager.GetValue(index);
                    var valueInBytes = BitConverter.GetBytes(value);
                    block_send(valueInBytes);
                    break;
                case Command.Shutdown:
                    return;
                case Command.Update:
                    if (!isUpdateRunning)
                    {
                        Task.Run(() =>
                        {
                            isUpdateRunning = true;
                            hardwareManager.Update();
                            isUpdateRunning = false;
                        }, updateCts.Token);
                    }
                    break;
                default:
                    throw new ArgumentOutOfRangeException(nameof(command), command, "Unknown command");
            }
        }
    }



    private static Socket Connect(int port)
    {
        var client = new Socket(AddressFamily.InterNetwork, SocketType.Stream, ProtocolType.Tcp);
        client.Connect(new IPEndPoint(IPAddress.Parse(Address), port));

        var checkBytes = Encoding.UTF8.GetBytes(Check);
        var readBuf = new byte[checkBytes.Length];
        var res = client.Receive(readBuf);

        var str = Encoding.UTF8.GetString(readBuf);
        if (str != Check)
        {
            throw new Exception("Invalid client. Check : " + str + "byte received: " + res);
        }

        client.Send(Encoding.UTF8.GetBytes(CheckResponse));

        Logger.Info("Connected to " + Address + ":" + port);
        return client;
    }

    private void block_send(byte[] bytes)
    {
        var bytesSend = _client.Send(bytes);
        if (bytesSend != bytes.Length)
            throw new InvalidDataException("byte send " + bytesSend + " != byte to send " + bytes.Length);
    }

    private int block_read()
    {
        var bytesRead = _client.Receive(_buffer);
        if (bytesRead != _buffer.Length)
            throw new InvalidDataException("byte read " + bytesRead + " != " + _buffer.Length);

        return BitConverter.ToInt32(_buffer, 0);
    }

    public void Shutdown()
    {
        _client.Dispose();
        _client.Close();

        Logger.Info("Shutdown server");
    }
}