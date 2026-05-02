# Documentacion de Endpoints

## Base URL

- Local: http://127.0.0.1:3000

## Notas generales

- Todos los endpoints actuales responden en formato JSON.
- Los handlers no definen codigos HTTP personalizados; en errores de repositorio suelen devolver valores por defecto (por ejemplo, listas vacias, false o un objeto con mensaje de error).

## Entidades

### Persona

- Modelo completo (respuesta principal):

```json
{
  "id": 1,
  "name": "Juan",
  "apellido": "Perez"
}
```

- Modelo para crear o actualizar por id:

```json
{
  "name": "Juan",
  "apellido": "Perez"
}
```

### Pais

- Modelo completo (respuesta principal):

```json
{
  "id": 1,
  "name": "Argentina",
  "id_persona": 1
}
```

- Modelo para crear o actualizar por id:

```json
{
  "name": "Argentina",
  "id_persona": 1
}
```

## Endpoints de Personas

### 1. Obtener personas

- Metodo: GET
- Ruta: /api/personas
- Body: no requiere
- Respuesta exitosa: arreglo de Persona

Ejemplo de respuesta:

```json
[
  {
    "id": 1,
    "name": "Juan",
    "apellido": "Perez"
  }
]
```

### 2. Crear persona

- Metodo: POST
- Ruta: /api/personas
- Body: NuevaPersona
- Respuesta exitosa: Persona creada

Ejemplo de request:

```json
{
  "name": "Ana",
  "apellido": "Lopez"
}
```

### 3. Eliminar persona por id

- Metodo: DELETE
- Ruta: /api/personas/{id}
- Parametros de ruta:
  - id: i32
- Body: no requiere
- Respuesta: boolean

Ejemplo de respuesta:

```json
true
```

### 4. Actualizar persona por id

- Metodo: PUT
- Ruta: /api/personas/{id}
- Parametros de ruta:
  - id: i32
- Body: ActualizarPersona
- Respuesta exitosa: Persona actualizada

Ejemplo de request:

```json
{
  "name": "Carlos",
  "apellido": "Gomez"
}
```

### 5. Actualizar persona con id en body

- Metodo: PUT
- Ruta: /api/personas
- Body: Persona (incluye id)
- Respuesta exitosa: Persona actualizada

Ejemplo de request:

```json
{
  "id": 1,
  "name": "Carlos",
  "apellido": "Gomez"
}
```

## Endpoints de Paises

### 1. Obtener paises

- Metodo: GET
- Ruta: /api/paises
- Body: no requiere
- Respuesta exitosa: arreglo de Pais

Ejemplo de respuesta:

```json
[
  {
    "id": 1,
    "name": "Argentina",
    "id_persona": 1
  }
]
```

### 2. Crear pais

- Metodo: POST
- Ruta: /api/paises
- Body: NuevoPais
- Respuesta exitosa: Pais creado

Ejemplo de request:

```json
{
  "name": "Chile",
  "id_persona": 1
}
```

### 3. Eliminar pais por id

- Metodo: DELETE
- Ruta: /api/paises/{id}
- Parametros de ruta:
  - id: i32
- Body: no requiere
- Respuesta: boolean

Ejemplo de respuesta:

```json
true
```

### 4. Actualizar pais por id

- Metodo: PUT
- Ruta: /api/paises/{id}
- Parametros de ruta:
  - id: i32
- Body: ActualizarPais
- Respuesta exitosa: Pais actualizado

Ejemplo de request:

```json
{
  "name": "Uruguay",
  "id_persona": 2
}
```

### 5. Actualizar pais con id en body

- Metodo: PUT
- Ruta: /api/paises
- Body: Pais (incluye id)
- Respuesta exitosa: Pais actualizado

Ejemplo de request:

```json
{
  "id": 1,
  "name": "Uruguay",
  "id_persona": 2
}
```

## Ejemplos rapidos con curl

### Personas

```bash
curl -X GET http://127.0.0.1:3000/api/personas
```

```bash
curl -X POST http://127.0.0.1:3000/api/personas \
  -H "Content-Type: application/json" \
  -d '{"name":"Ana","apellido":"Lopez"}'
```

### Paises

```bash
curl -X GET http://127.0.0.1:3000/api/paises
```

```bash
curl -X POST http://127.0.0.1:3000/api/paises \
  -H "Content-Type: application/json" \
  -d '{"name":"Chile","id_persona":1}'
```
