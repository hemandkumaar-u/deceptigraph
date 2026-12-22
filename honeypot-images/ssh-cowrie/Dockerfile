FROM python:3.12-slim
WORKDIR /app
COPY server.py /app/server.py
EXPOSE 2222
ENV PYTHONUNBUFFERED=1
CMD ["python", "/app/server.py"]
