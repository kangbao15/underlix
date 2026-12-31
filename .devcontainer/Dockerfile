FROM archlinux:base-devel

RUN pacman-key --init && pacman-key --populate archlinux

RUN pacman -Syu --noconfirm --needed \
    archiso git git-lfs sudo nano vim openssh which man-db man-pages base-devel

RUN useradd -m -G wheel -s /bin/bash vscode \
    && echo "vscode ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/vscode \
    && chmod 0440 /etc/sudoers.d/vscode

USER vscode
WORKDIR /home/vscode
