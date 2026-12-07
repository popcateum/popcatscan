FROM node:24-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends python3 python3-venv ca-certificates && rm -rf /var/lib/apt/lists/* \
    && for version in 0.4.2 0.4.3; do python3 -m venv "/opt/vyper-$version" \
       && "/opt/vyper-$version/bin/pip" install --no-cache-dir "vyper==$version" || exit 1; done
WORKDIR /worker
COPY compiler/package*.json ./
RUN npm ci --omit=dev --ignore-scripts --no-audit --no-fund
COPY compiler/catalog.json compiler/download.py ./
RUN python3 -B download.py
COPY compiler/compile.cjs compiler/worker.py compiler/compile_vyper.py src/blockchain_live/verify.py ./
USER node
EXPOSE 8080
CMD ["python3", "-B", "worker.py"]
