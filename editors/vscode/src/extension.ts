import * as vscode from 'vscode';
import * as path from 'path';
import { promisify } from 'node:util';
import { execFile } from 'child_process';
import {
    LanguageClient,
    LanguageClientOptions,
    Executable,
    TransportKind
} from 'vscode-languageclient/node';

let client: LanguageClient;

const execute = promisify(execFile);

async function getKmlVersion(executablePath: string): Promise<string> {
    const { stdout } = await execute(executablePath, ['--version']);
    const version = extractKmlVersion(stdout);
    if (!version) {
        throw new Error('Invalid kml --version output');
    }
    return version;
}

export function extractKmlVersion(versionOutput: string): string | null {
    const match = versionOutput.trim().match(/^(?:(?:kml|katana-markdown-linter)\s+)?(\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?)$/);
    return match ? match[1] : null;
}

export function getVersionLine(versionOutput: string): string | null {
    const version = extractKmlVersion(versionOutput);
    if (!version) {
        return null;
    }

    return version.split('.').slice(0, 2).join('.');
}

export function isCompatible(version: string, extensionVersion: string): boolean {
    const versionLine = getVersionLine(version);
    const extensionVersionLine = getVersionLine(extensionVersion);

    return versionLine !== null && versionLine === extensionVersionLine;
}

export async function activate(context: vscode.ExtensionContext) {
    const extensionVersion = String(context.extension.packageJSON.version);
    const outputChannel = vscode.window.createOutputChannel('KatanA Markdown Linter', { log: true });
    context.subscriptions.push(outputChannel);
    const config = vscode.workspace.getConfiguration('kml');
    let executablePath = config.get<string>('executablePath') || 'kml';

    // If it's a relative path, resolve it relative to the workspace root if available
    if (executablePath !== 'kml' && !path.isAbsolute(executablePath)) {
        const workspaceFolders = vscode.workspace.workspaceFolders;
        if (workspaceFolders) {
            executablePath = path.resolve(workspaceFolders[0].uri.fsPath, executablePath);
        }
    }

    try {
        await startServer(executablePath, extensionVersion, outputChannel);
    } catch (error: unknown) {
        const message = error instanceof Error ? error.message : String(error);
        outputChannel.appendLine(message);
        void vscode.window.showErrorMessage(
            'Failed to start ' + executablePath + ': ' + message, 'Open Settings'
        ).then(selection => {
            if (selection === 'Open Settings') {
                return vscode.commands.executeCommand('workbench.action.openSettings', 'kml.executablePath');
            }
            return undefined;
        });
        throw error;
    }
}

async function startServer(executablePath: string, extensionVersion: string, outputChannel: vscode.LogOutputChannel) {
    outputChannel.appendLine(`Checking KatanA Markdown Linter version from: ${executablePath}`);
    const version = await getKmlVersion(executablePath);
    outputChannel.appendLine(`Found kml version: ${version}`);
    if (!isCompatible(version, extensionVersion)) {
        const versionLine = getVersionLine(extensionVersion);
        const expectedVersion = versionLine ? `^${versionLine}.0` : 'the version declared by this extension';
        vscode.window.showWarningMessage(
            `KatanA Markdown Linter version ${version} might be incompatible with this extension. Expected ${expectedVersion}.`,
            'Open Settings'
        ).then(selection => {
            if (selection === 'Open Settings') {
                vscode.commands.executeCommand('workbench.action.openSettings', 'kml.executablePath');
            }
        });
    }

    outputChannel.appendLine(`Starting KatanA Markdown Linter LSP from: ${executablePath}`);

    const serverOptions: Executable = {
        command: executablePath,
        args: ['lsp'],
        options: {
            env: { ...process.env, RUST_LOG: 'info' }
        },
        transport: TransportKind.stdio
    };

    const clientOptions: LanguageClientOptions = {
        documentSelector: [{ scheme: 'file', language: 'markdown' }],
        synchronize: {
            fileEvents: vscode.workspace.createFileSystemWatcher('**/.markdownlint.{json,jsonc}')
        },
        outputChannel: outputChannel
    };

    client = new LanguageClient(
        'kml',
        'KatanA Markdown Linter',
        serverOptions,
        clientOptions
    );

    await client.start();
    outputChannel.appendLine('KatanA Markdown Linter LSP is ready.');
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) {
        return undefined;
    }
    return client.stop();
}
