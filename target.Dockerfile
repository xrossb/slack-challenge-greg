FROM ubuntu

ENV USER=ubuntu
ENV PASS=secret

RUN apt-get update && apt-get install sudo openssh-server -y
RUN useradd -G sudo -s /bin/bash -u 1000 ${USER}
RUN echo "${USER}:${PASS}" | chpasswd

EXPOSE 22
CMD ["/usr/sbin/init"]
