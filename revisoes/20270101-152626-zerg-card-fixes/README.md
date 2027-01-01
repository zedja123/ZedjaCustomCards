# Revisão de cartas Zerg

Alterações aplicadas ao `Zerg.cdb` e aos scripts Lua/Rust correspondentes.

- Overlord agora exige somente 2 monstros EARTH Insect; a restrição de incluir Zerg foi removida.
- Spawning Pool, Spreading Creep, Queen e Hive podem ser ativadas da mão quando há um monstro Zerg ou Zerg Hatchery com a face para cima.
- O Overlord, ao ser Link Summoned, pode ativar uma Zerg Hatchery ou uma Zerg Continuous Trap da mão, Deck ou Cemitério.
- Overlord recebeu Quick Effect para devolver 1 Fusion Zerg controlada ao Extra Deck e realizar uma Fusion Summon de um Fusion Zerg usando monstros controlados.

O backup desta pasta contém os arquivos anteriores à revisão. A validação Lua automática não foi executada porque `luac` não está instalado neste ambiente; os arquivos foram revisados por busca estrutural. Recomenda-se um duelo curto no simulador para validar especialmente a ativação do Overlord a partir do Deck/Cemitério e o novo efeito de Fusion.
