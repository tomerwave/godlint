load().catch(() => []);
pending.then(read, (error: unknown) => null);
pending.catch(function () { return undefined; });
pending.then(ok, () => {});
