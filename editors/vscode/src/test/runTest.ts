import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import * as path from 'node:path';
import { runTests } from '@vscode/test-electron';

async function main(): Promise<void> {
	const data = await mkdtemp(path.join(tmpdir(), 'kml-vscode-'));
	try {
		await runTests({
			version: 'stable',
			extensionDevelopmentPath: path.resolve(__dirname, '../..'),
			extensionTestsPath: path.resolve(__dirname, 'suite/index'),
			launchArgs: ['--disable-extensions', '--disable-gpu', '--user-data-dir=' + data]
		});
	} finally {
		await rm(data, { recursive: true });
	}
}

main().catch((error: unknown) => {
	console.error('Failed to run VS Code extension tests', error);
	process.exitCode = 1;
});
