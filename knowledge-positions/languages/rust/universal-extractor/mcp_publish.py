"""Standard MCP transport for existing Arrow KP batches; no storage-specific logic."""
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

async def publish(server: StdioServerParameters, batches, tool_name, argument_mapping):
    """Mapping receives the original Arrow batches and returns native tool arguments.
    Preserve positions, observations and source identity in the mapping.
    No readback, retry, or reinterpretation of the destination's response.
    """
    async with stdio_client(server) as (reader, writer):
        async with ClientSession(reader, writer) as session:
            await session.initialize()
            tools = await session.list_tools()
            if not any(tool.name == tool_name for tool in tools.tools):
                raise ValueError(f"Destination does not advertise {tool_name}")
            result = await session.call_tool(tool_name, argument_mapping(batches))
            if result.isError:
                raise RuntimeError(str(result.content))
            return result
