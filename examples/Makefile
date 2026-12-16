CARGO ?= cargo
PORT ?= 8080

.PHONY: show serve html test clean

# Sobe o servidor e tenta abrir o navegador; em host sem DISPLAY a URL é impressa.
show:
	$(CARGO) run --release -- --open --port $(PORT)

serve:
	$(CARGO) run --release -- --port $(PORT)

# Exporta o HTML final de todas as rotas para out/.
html:
	$(CARGO) run --release -- --export out

test:
	$(CARGO) test

clean:
	$(CARGO) clean
	rm -rf out
