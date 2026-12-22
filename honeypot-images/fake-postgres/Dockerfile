FROM python:3.12-slim
WORKDIR /app
COPY pg_trap.py /app/pg_trap.py
EXPOSE 5432
ENV PYTHONUNBUFFERED=1
CMD ["python", "/app/pg_trap.py"]
