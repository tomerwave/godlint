task.then(() => []);
task.catch(error => { report(error); return null; });
task.then(read, err => { throw err; });
task.catch(() => [defaultValue]);
task.catch(recover);
