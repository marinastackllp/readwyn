import * as cloudflare from "@pulumi/cloudflare";
import * as pulumi from "@pulumi/pulumi";

const config = new pulumi.Config();
const accountId = config.require("accountId");
const domain = config.get("domain") ?? "readwyn.com";
const projectName = config.get("projectName") ?? "readwyn";
// Cloudflare binds the project to the ID of its GitHub repository and cannot change it: another
// repository, also one with the same name, needs a new project with another name.
const pagesProject = config.get("pagesProject") ?? "readwyn";
const downloadsHost = `${config.get("downloadsHost") ?? "downloads"}.${domain}`;
const repositoryOwner = config.get("repositoryOwner") ?? "marinastackllp";
const repository = config.get("repository") ?? "readwyn";
const zolaVersion = config.get("zolaVersion") ?? "0.23.6";

const zone = cloudflare.getZoneOutput({ filter: { name: domain, account: { id: accountId } } });
const zoneId = zone.id;

const buildEnv = { ZOLA_VERSION: { type: "plain_text", value: zolaVersion } };
const project = new cloudflare.PagesProject("site", {
    accountId,
    name: pagesProject,
    productionBranch: "main",
    source: {
        type: "github",
        config: {
            owner: repositoryOwner,
            repoName: repository,
            productionBranch: "main",
            productionDeploymentsEnabled: true,
            previewDeploymentSetting: "all",
            prCommentsEnabled: true,
            pathIncludes: ["site/*", "tools/site", "Cargo.toml"],
        },
    },
    buildConfig: {
        buildCommand: "tools/site build",
        destinationDir: "site/public",
        rootDir: "",
        buildCaching: true,
    },
    deploymentConfigs: {
        production: { buildImageMajorVersion: 3, envVars: buildEnv },
        preview: { buildImageMajorVersion: 3, envVars: buildEnv },
    },
});

// A proxied CNAME at the apex works through CNAME flattening.
for (const [key, name] of [["apex", domain], ["www", `www.${domain}`]] as const) {
    new cloudflare.PagesDomain(`site-${key}`, { accountId, projectName: project.name, name });
    new cloudflare.DnsRecord(`site-${key}`, {
        zoneId,
        name,
        type: "CNAME",
        content: project.subdomain,
        proxied: true,
        ttl: 1,
        comment: "readwyn.com on Cloudflare Pages (infrastructure/landing-page)",
    });
}

// A zone has one ruleset for each phase: add a new rule of a phase to the ruleset that has it.
new cloudflare.Ruleset("www-redirect", {
    zoneId,
    name: "Redirects of readwyn.com",
    kind: "zone",
    phase: "http_request_dynamic_redirect",
    rules: [{
        description: `www.${domain} to ${domain}`,
        expression: `(http.host eq "www.${domain}")`,
        action: "redirect",
        actionParameters: {
            fromValue: {
                statusCode: 301,
                preserveQueryString: true,
                targetUrl: { expression: `concat("https://${domain}", http.request.uri.path)` },
            },
        },
    }],
});

// Cloudflare Pages serves no file larger than 25 MiB, and a panorama is 43 MB.
const downloads = new cloudflare.R2Bucket("downloads", { accountId, name: `${projectName}-downloads` });
new cloudflare.R2CustomDomain("downloads", {
    accountId,
    bucketName: downloads.name,
    domain: downloadsHost,
    zoneId,
    enabled: true,
    minTls: "1.2",
});

// A file never changes at its address, so the cache keeps it for a year.
// The book lists (`/book-lists/`) change at their addresses, so they are not here.
const hashedPaths = ["library3d", "icons", "fonts", "books"]
    .map((folder) => `starts_with(http.request.uri.path, "/${folder}/")`)
    .join(" or ");
const year = 365 * 24 * 60 * 60;
new cloudflare.Ruleset("downloads-cache", {
    zoneId,
    name: "Cache rules of readwyn.com",
    kind: "zone",
    phase: "http_request_cache_settings",
    rules: [{
        description: "The materials of the 3D library, the accent icons, the fonts, and the books with their covers: cached for a year",
        expression: `(http.host eq "${downloadsHost}" and (${hashedPaths}))`,
        action: "set_cache_settings",
        actionParameters: {
            cache: true,
            // An error is no file: without this, the cache keeps a 404 for a year too.
            edgeTtl: {
                mode: "override_origin",
                default: year,
                statusCodeTtls: [{ statusCodeRange: { from: 400 }, value: -1 }],
            },
            browserTtl: { mode: "override_origin", default: year },
        },
    }],
});

// The Free plan counts only in periods of 10 s, matches only on the path, and has one rate limiting
// rule.
// The largest tier of the 3D library is about 300 files: the app waits 10 s after a 429 and asks
// again, at most 3 times for a file (`BUSY_TRIES`).
new cloudflare.Ruleset("downloads-rate-limit", {
    zoneId,
    name: "Rate limiting rules of readwyn.com",
    kind: "zone",
    phase: "http_ratelimit",
    rules: [{
        description: "The materials of the 3D library, the accent icons, the fonts, and the books with their covers: 100 requests in 10 s for each address",
        expression: `(${hashedPaths})`,
        action: "block",
        ratelimit: {
            characteristics: ["ip.src", "cf.colo.id"],
            period: 10,
            requestsPerPeriod: 100,
            mitigationTimeout: 10,
        },
    }],
});

export const pagesUrl = pulumi.interpolate`https://${project.subdomain}`;
export const siteUrl = `https://${domain}`;
export const downloadsUrl = `https://${downloadsHost}`;
