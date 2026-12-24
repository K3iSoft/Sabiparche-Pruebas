# Segunda campaña pública de Sabiparche: R652 → R653

Registro de la segunda campaña en ramas derivadas, sin modificar main, las 55 referencias históricas ni el repositorio de producción. Todos los datos son del proyecto público sintético.

- 55 referencias históricas conservadas literalmente; 10 ramas nuevas antes de este índice; PR #27 integrada por squash solo en prueba/segunda-R652/bootstrap, PR #28 creada tras interrupción y mantenida abierta a la espera de autorización específica para squash.
- 75/75 controles de biblioteca reconstruidos de los casos históricos: seguridad, release (plan de evidencias, no release real), integración sintética, revert verificado, workflow; 15 por familia; resultados R652 y R653 idénticos. Código del banco sintético y resultados separados. Las cinco familias tienen sus propias ramas y commits públicos de esta segunda campaña.
- GitHub App instalada verificada; bootstrap creado y repetido sin duplicar; publicación real por sb; CI y check causal reales; 16/16 ejecuciones Actions completadas con éxito antes del índice. Sincronización positiva, validación fallida sin tocar el proyecto, cambio remoto durante la validación rechazado y push obsoleto rechazado. Interrupción del proceso exactamente tras publish_confirmed, reanudación del mismo commit, PR #28 y check, repetición sin duplicar.
- Defecto encontrado en R652: el squash de #27 cambia el SHA sin cambiar árbol ni parche. Reconciliación rechazaba el historial previo; reanudar después de integrar rechazaba identidad final. R653 conserva las transiciones anteriores, guarda prueba de equivalencia enlazada y permite únicamente registrar la integración PR observada después de CI finalizado; el journal y linaje corregidos son idempotentes byte a byte. El intento deliberado de restaurar estado local antiguo tras ancla remota nueva se rechazó, igual que manipular el diario y cruzar identidades.
- R653 Windows candidata: 119/119 controles dirigidos fuera de SCAN, 75/75 históricos, 7/7 pruebas específicas de linaje. SCAN no se ha repetido; Linux nativo pendiente de verificación de la misma delta en el momento de este índice. No se publica código de producción, credenciales, diarios privados ni ejecutables.

Las pruebas históricas de HTTP 429/5xx reales, ruleset real, merge_group y webhook real figuraban pendientes; no se declaran realizadas por esta campaña.

## Cierre posterior de Linux nativo (R653)
Mismas 298 fuentes, tres cambios de Sabigit. 119/119 regresiones fuera de SCAN, 75/75 históricos y 7/7 específicos de linaje en Linux (201/201). Windows también 201/201, total 402 controles locales R653. La publicación externa real se hizo desde Windows con la GitHub App instalada; en Linux se contrastó el linaje real recuperado y la misma lógica sin repetir las publicaciones. No se repitió SCAN. El binario R653 está publicado en el REPO autorizado de Windows y la custodia Linux; R652 se conserva. El bundle de evidencia publicado se recuperó desde GitHub con bytes idénticos y verificación positiva.

### GUI nativa, contraste adicional R653/R654

R653: 13 controles positivos/negativos acreditados por GUI Linux; la sincronizacion revelo ausencia del parametro obligatorio de validacion. R654 candidata: 18/18 controles Linux, incluidos 5 de sincronizacion real con la rama de evidencias, rollback y relectura. Las 298 fuentes se cotejaron en Linux y Windows, con una unica fuente GUI distinta. Windows GUI pendiente de contraste interactivo; no se declara cierre completo. R653 sigue publicada. No se repitio SCAN, no se integro PR28. Registro: GUI-R654.json.
