## Como rodar

### Instalação e execução

O jogo usa a engine Bevy 0.20.1 e requer Rust 1.97.1 ou mais recente.

```bash
git clone https://github.com/warubert/crablo.git
cd crablo
cargo run
```

### Testes automatizados

Execute `cargo test` para verificar as regras de turnos, combate, coleta de
moedas, movimento, navegação e coordenadas isométricas. Esses testes não abrem
uma janela e não verificam a renderização ou os cliques reais do mouse.
Os testes ficam em `tests/unit/`, separados por arquivo de código testado e
vinculados como testes unitários aos seus módulos.

## Como jogar

O jogo é por turnos: no turno do jogador, use o painel no canto inferior
direito para escolher **Mover**, **Atacar** ou **Encerrar turno**. Ao escolher
**Mover**, os tiles alcançáveis aparecem em tons de vermelho. O Warrior pode se
mover até 5 tiles por ação; passe o mouse sobre um destino válido para visualizar
o caminho e clique para percorrê-lo como uma única ação. O caminho contorna monstros;
ao escolher um monstro distante como destino, o jogador avança até ficar
adjacente a ele. **Atacar** fica habilitado quando há um monstro adjacente;
ao selecionar essa ação, os tiles adjacentes atacáveis aparecem em laranja.
Clique no tile destacado ocupado pelo monstro que deseja atacar. Um tile vazio
ou um monstro fora do alcance não consome o turno, e a seleção continua ativa.
Depois de mover ou
atacar, cada monstro vivo age uma vez; **Encerrar turno** passa a vez aos
monstros sem realizar uma ação do jogador.
Use as setas **↑/↓** para navegar pelas opções e **Enter** para selecionar.
Pressione **Esc** durante a seleção de movimento ou ataque para voltar ao menu
de ações sem gastar o turno. Também é possível selecionar as opções pelo mouse.
Os textos usam a fonte Lato incluída em `assets/fonts/`, com suporte a acentos
do português; sua licença está em `assets/fonts/OFL.txt`.
Cada monstro ataca se estiver adjacente ao jogador; caso contrário, avança até
3 tiles em direção ao jogador, um tile por vez, com a mesma animação do Warrior.
Um monstro sem caminho livre passa sua vez. Cliques em paredes,
fora do mapa ou em destinos inacessíveis não consomem o turno. As moedas são
coletadas ao entrar no tile correspondente. A partida termina quando o jogador
morre ou todos os monstros são derrotados.

## Estrutura do código

```
src/
├── main.rs       # App Bevy, recursos do jogo, entrada, HUD e estados
├── game.rs       # Orquestra turnos, combate, moedas e comandos do jogo
├── movement.rs   # Avanço temporizado de caminhos compartilhado por jogador e monstros
├── ui/
│   ├── window.rs      # Componentes reutilizáveis de janelas e botões
│   └── action_menu.rs # Estado e opções específicas do menu de ações
├── personagens/
│   ├── mod.rs        # Exportações do domínio
│   ├── interface.rs  # Trait PlayerActions, alcance e resultado do movimento
│   └── warrior/
│       └── mod.rs    # Implementação do jogador Warrior
├── monstros/
│   ├── mod.rs        # Exportações do domínio
│   ├── interface.rs  # Trait MonsterBehavior, alcance e ações
│   └── goblin/
│       └── mod.rs    # Implementação do monstro Goblin
├── mapas/
│   ├── mod.rs        # Exportações e constantes compartilhadas
│   ├── interface.rs  # Trait GameMap, posição e tile
│   ├── geometry.rs   # Coordenadas isométricas e distância
│   └── mapa1/
│       └── mod.rs    # Implementação do Mapa1 e BFS
├── entities.rs   # Texto flutuante de dano e ouro
└── renderer.rs   # Malha 2D Bevy para mapa, caminho e personagens
tests/
└── unit/
    ├── game.rs       # Turnos e regras do jogo
    ├── geometry.rs   # Coordenadas isométricas
    ├── mapa1.rs      # Navegação e tiles do mapa
    ├── goblin.rs     # Comportamento do monstro
    ├── renderer.rs   # Prévias visuais de movimento e ataque
    └── warrior.rs    # Estado e movimento do jogador
```

### Principais componentes

- **`Game`** (`game.rs`) — coordena os componentes e a ordem dos turnos, usando tipos genéricos para os três domínios
- **`PlayerActions` / `Warrior`** (`personagens/`) — interface e implementação do estado e movimento do jogador
- **`MonsterBehavior` / `Goblin`** (`monstros/`) — interface, decisões e movimento temporizado dos monstros
- **`TimedMovement`** (`movement.rs`) — percorre caminhos um tile por vez, compartilhando o mesmo intervalo entre Warrior e goblins
- **`GameMap` / `Mapa1`** (`mapas/`) — acesso aos tiles e cálculo de caminhos por BFS; jogador e monstros dependem da interface
- **`to_screen()` / `to_tile()`** (`mapas/geometry.rs`) — conversão entre coordenadas de tile e coordenadas de tela (projeção isométrica)
- **`GameSession`** (`main.rs`) — conecta entrada do Bevy às regras independentes do jogo
- **`ui::window`** (`ui/window.rs`) — cria painéis e botões reutilizáveis com layout, estado visual e desabilitação
- **`ui::action_menu`** (`ui/action_menu.rs`) — controla foco, navegação e modo de seleção sem acoplar o menu ao domínio do jogo
- **`renderer.rs`** — constrói a malha 2D isométrica e atualiza hover/caminho
- **`DmgText`** (`entities.rs`) — textos animados flutuantes para feedback visual de dano e ouro

Para acrescentar uma implementação, crie uma subpasta na pasta do domínio,
implemente a trait de `interface.rs` e declare/exporte o módulo em `mod.rs`.
As implementações atuais são selecionadas na construção de `Game`. Atualmente
uma partida usa um único tipo concreto de monstro por vez.

## Estados do jogo

```
Menu → Playing → GameOver → Menu
```
