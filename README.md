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
direito para escolher **Mover**, **Atacar** ou **Encerrar turno**. Ao escolher **Mover**, os tiles
alcançáveis aparecem em tons de vermelho. O Warrior pode se mover até 5 tiles
por ação; em cada turno, o jogador pode fazer um movimento e um ataque, em
qualquer ordem, ou encerrar o turno antes de usar ambos. Passe o mouse sobre um
destino válido para visualizar o caminho e clique para percorrê-lo como uma
única ação. O caminho contorna monstros;
ao escolher um monstro distante como destino, o jogador avança até ficar
adjacente a ele. **Atacar** fica habilitado quando há um alvo para pelo menos
um dos tipos disponíveis. Selecione **Corpo a corpo** para atacar um monstro
adjacente ou **À distância** para atingir um monstro até 5 tiles nas quatro
direções dos eixos do mapa, sem diagonais. Paredes bloqueiam o disparo e um
monstro bloqueia alvos atrás dele. Os tiles atacáveis aparecem em laranja.
Clique no tile destacado ocupado pelo monstro que deseja atacar. Um tile vazio
ou um monstro fora do alcance não consome a ação, e a seleção continua ativa.
Depois de usar movimento e ataque, cada monstro vivo age uma vez;
**Encerrar turno** passa a vez aos monstros mesmo que ainda haja uma ação
disponível.
Use as setas **↑/↓** para navegar pelas opções e **Enter** para selecionar.
Pressione **Esc** para voltar uma etapa sem gastar o turno: da escolha do alvo
ao tipo de ataque, e daí ao menu de ações. Também é possível selecionar as
opções pelo mouse.
Os textos usam a fonte Lato incluída em `assets/fonts/`, com suporte a acentos
do português; sua licença está em `assets/fonts/OFL.txt`.
Goblins comuns atacam se estiverem adjacentes ao jogador; caso contrário,
avançam até 3 tiles em sua direção. O goblin arqueiro ataca à distância quando
está a até 5 tiles e, fora desse alcance, também avança até 3 tiles. Os
movimentos acontecem um tile por vez, com a mesma animação do Warrior; o
arqueiro é identificado pelo capuz verde e pelo arco. Um monstro sem caminho
livre passa sua vez. Cliques em paredes,
fora do mapa ou em destinos inacessíveis não consomem o turno. As moedas são
coletadas ao entrar no tile correspondente. A partida termina quando o jogador
morre ou todos os monstros são derrotados.

## Estrutura do código

```
src/
├── main.rs       # App Bevy, recursos do jogo, entrada, HUD e estados
├── game.rs       # Orquestra turnos, combate, moedas e comandos do jogo
├── ataques/
│   ├── mod.rs        # Exportações do domínio
│   ├── interface.rs  # Trait Attack
│   ├── geometry.rs   # Cálculo compartilhado das linhas de ataque
│   ├── melee/
│   │   └── mod.rs    # Ataque corpo a corpo
│   └── ranged/
│       └── mod.rs    # Ataque à distância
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
│   ├── goblin/
│       └── mod.rs    # Implementação do monstro Goblin
│   ├── goblin_archer/
│   │   └── mod.rs    # Implementação do monstro GoblinArcher
│   └── monster.rs    # Enumeração de tipos de monstro usada na partida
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
    ├── attacks.rs    # Alcance, direções e bloqueios dos ataques
    ├── game.rs       # Turnos e regras do jogo
    ├── geometry.rs   # Coordenadas isométricas
    ├── mapa1.rs      # Navegação e tiles do mapa
    ├── goblin.rs     # Comportamento do goblin comum
    ├── goblin_archer.rs # Comportamento do goblin arqueiro
    ├── renderer.rs   # Prévias visuais de movimento e ataque
    └── warrior.rs    # Estado e movimento do jogador
```

### Principais componentes

- **`Game`** (`game.rs`) — coordena os componentes e a ordem dos turnos, usando tipos genéricos para os três domínios
- **`PlayerActions` / `Warrior`** (`personagens/`) — interface e implementação do estado e movimento do jogador
- **`Attack`** (`ataques/interface.rs`) — contrato de nome, dano e tiles selecionáveis; o Warrior fornece a lista de ataques ao jogo e ao menu
- **`MonsterBehavior` / `Goblin` / `GoblinArcher`** (`monstros/`) — interface e comportamentos dos monstros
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
As implementações atuais são selecionadas na construção de `Game`; a enumeração
`Monster` permite combinar diferentes tipos de monstro na mesma partida.

O alcance padrão do ataque à distância é definido por
`DEFAULT_RANGED_ATTACK_RANGE` em `src/personagens/warrior/mod.rs`. Também é
possível construir um Warrior com outro alcance por
`Warrior::with_ranged_attack_range(position, range)`. Para acrescentar um tipo
de ataque, implemente `Attack` e inclua a implementação na lista de ataques do
personagem, por exemplo com `Warrior::with_attacks(position, attacks)`; o menu
é gerado a partir dessa lista. Goblins comuns usam somente o ataque corpo a
corpo, enquanto o goblin arqueiro ataca a até 5 tiles.

## Estados do jogo

```
Menu → Playing → GameOver → Menu
```
