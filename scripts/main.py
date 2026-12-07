


from local.prepare_daemon import prepare_daemon
from local.prepare_docker import prepare_docker


def main():
    prepare_docker()
    prepare_daemon()
    print("> Done!")


if __name__ == "__main__":
    main()