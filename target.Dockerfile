FROM ubuntu

RUN apt-get update && apt-get install openssh-server -y
RUN echo "PermitRootLogin yes" >> /etc/ssh/sshd_config

ARG PASS=secret

RUN mkdir /home/root
RUN chown root:root /home/root
RUN chmod 700 /home/root
RUN echo "root:${PASS}" | chpasswd

EXPOSE 22
CMD ["/usr/sbin/init"]
