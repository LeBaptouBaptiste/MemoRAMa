using Api;
using Microsoft.EntityFrameworkCore;

var builder = WebApplication.CreateBuilder(args);

// APP_NAME vient de compose.yaml (local) ou de deploy/quadlet/itherys-app.env (prod).
var appName = builder.Configuration["APP_NAME"] ?? "app";

// Prod : secret podman itherys-app-connection-string (ConnectionStrings__Default).
var connectionString = builder.Configuration.GetConnectionString("Default")
    ?? throw new InvalidOperationException("ConnectionStrings:Default is not configured.");

builder.Services.AddDbContext<AppDbContext>(o => o.UseNpgsql(connectionString));
builder.Services.AddHealthChecks().AddDbContextCheck<AppDbContext>("db");
builder.Services.AddProblemDetails();

var app = builder.Build();

await MigrateAsync(app);

app.UseExceptionHandler();

app.MapHealthChecks("/health");

var api = app.MapGroup("/api");

// Endpoint d'exemple : prouve que la chaine front -> proxy -> API -> base fonctionne.
api.MapGet("/hello", async (AppDbContext db) =>
{
    db.Visits.Add(new Visit { At = DateTimeOffset.UtcNow });
    await db.SaveChangesAsync();
    var visits = await db.Visits.CountAsync();
    return new HelloResponse($"Bonjour de {appName}", visits);
});

app.Run();

// Migrations EF au demarrage ; on reessaie tant que le conteneur Postgres demarre.
static async Task MigrateAsync(WebApplication app)
{
    using var scope = app.Services.CreateScope();
    var db = scope.ServiceProvider.GetRequiredService<AppDbContext>();
    if (!db.Database.IsRelational())
    {
        await db.Database.EnsureCreatedAsync();
        return;
    }

    for (var attempt = 1; ; attempt++)
    {
        try
        {
            await db.Database.MigrateAsync();
            return;
        }
        catch (Exception ex) when (attempt < 20)
        {
            app.Logger.LogWarning("Database not ready (attempt {Attempt}): {Message}", attempt, ex.Message);
            await Task.Delay(TimeSpan.FromSeconds(3));
        }
    }
}

public record HelloResponse(string Message, int Visits);

public partial class Program;
