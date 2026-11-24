using Microsoft.EntityFrameworkCore;

namespace Api;

public class AppDbContext(DbContextOptions<AppDbContext> options) : DbContext(options)
{
    public DbSet<Visit> Visits => Set<Visit>();
}

public class Visit
{
    public int Id { get; set; }
    public DateTimeOffset At { get; set; }
}
