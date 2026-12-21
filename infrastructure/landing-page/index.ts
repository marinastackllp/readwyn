// The Cloudflare resources of readwyn.com. docs/website/site.md, "Hosting", gives the setup.
//
// - A Cloudflare Pages project with the GitHub repository as its source: Cloudflare's own
//   builder runs tools/site build on each push and deploys site/public.
// - The domain and www as custom domains of the project, with their DNS records, and a
//   redirect from www to the domain.
// - An R2 bucket for the Linux packages, served on downloads.<domain>.
import * as cloudflare from "@pulumi/cloudflare";
import * as pulumi from "@pulumi/pulumi";

const config = new pulumi.Config();
const accountId = config.require("accountId");
const domain = config.get("domain") ?? "readwyn.com";
// The prefix of the names of the resources.
const projectName = config.get("projectName") ?? "readwyn";
// The Pages project. Cloudflare binds it to the ID of its GitHub repository, not to the name,
// and cannot change the ID: another repository, also one with the same name, needs a new
// project with another name (docs/website/site.md, "Another repository for the site").
const pagesProject = config.get("pagesProject") ?? "readwyn";
const downloadsHost = `${config.get("downloadsHost") ?? "downloads"}.${domain}`;
const repositoryOwner = config.get("repositoryOwner") ?? "marinastackllp";
const repository = config.get("repository") ?? "readwyn";
const zolaVersion = config.get("zolaVersion") ?? "0.23.6";

const zone = cloudflare.getZoneOutput({ filter: { name: domain, account: { id: accountId } } });
const zoneId = zone.id;

// The site. Cloudflare builds it from the repository with the v3 build image, which
// installs the Zola of ZOLA_VERSION (the stack config zolaVersion): keep it at the Zola that
// docs/website/site.md names. A push to main makes a production deployment; a push to
// another branch makes a preview, and a pull request gets a comment with its address. tools/site passes the version of Cargo.toml to the
// templates, and gives a preview the address of its deployment as base_url.
// The Cloudflare Pages GitHub app must have access to the repository (docs/website/site.md).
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
            // A commit that changes nothing of the site starts no build.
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

// The domain and www. A proxied CNAME at the apex works through CNAME flattening.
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

// www.<domain>/path goes to <domain>/path: the canonical host is https://<domain>, and http://
// and www redirect permanently to it (Cloudflare redirects http to https). A zone has one
// ruleset for each phase: if the zone already has dynamic redirects, add this rule to that
// ruleset instead.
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

// The Linux packages: tools/make-linux-packages makes them, a release uploads them. The
// download page links to <files_url>/<file> (site/config.toml). The bucket also holds the
// materials of the 3D library, the accent icons, and the fonts of the scripts (below).
// Cloudflare Pages serves no file larger than 25 MiB, and a panorama is 43 MB. A GET of a
// cached file shows cf-cache-status: HIT; a HEAD shows DYNAMIC. R2 egress is free, and the
// first 10 million reads of a month are free.
const downloads = new cloudflare.R2Bucket("downloads", { accountId, name: `${projectName}-downloads` });
new cloudflare.R2CustomDomain("downloads", {
    accountId,
    bucketName: downloads.name,
    domain: downloadsHost,
    zoneId,
    enabled: true,
    minTls: "1.2",
});

// The materials of the 3D library, downloads.<domain>/library3d/<sha256> (docs/library/3d.md,
// "The download of the materials"), the accent icons, downloads.<domain>/icons/<sha256>
// (docs/storage.md, "Accent icons"), and the fonts of the scripts,
// downloads.<domain>/fonts/<sha256> (docs/ui/design-assets.md, "The fonts of the scripts"). A
// file never changes at its address, so the cache keeps
// it for a year: a request that the cache answers does not reach R2, and R2 bills only the
// reads that reach it. A zone has one ruleset for each phase: if the zone already has cache
// rules or rate limiting rules, add these rules to those rulesets instead.
const hashedPaths = `starts_with(http.request.uri.path, "/library3d/") or starts_with(http.request.uri.path, "/icons/") or starts_with(http.request.uri.path, "/fonts/")`;
const year = 365 * 24 * 60 * 60;
new cloudflare.Ruleset("downloads-cache", {
    zoneId,
    name: "Cache rules of readwyn.com",
    kind: "zone",
    phase: "http_request_cache_settings",
    rules: [{
        description: "The materials of the 3D library, the accent icons, and the fonts: cached for a year",
        expression: `(http.host eq "${downloadsHost}" and (${hashedPaths}))`,
        action: "set_cache_settings",
        actionParameters: {
            cache: true,
            edgeTtl: { mode: "override_origin", default: year },
            browserTtl: { mode: "override_origin", default: year },
        },
    }],
});

// At most 600 requests a minute from one address (the owner, 2026-11-16): 100 in 10 s, as the
// Free plan counts only in periods of 10 s, matches only on the path, and counts by IP. The Free
// plan has one rate limiting rule, so all the paths share this rule and one count. The rule
// blocks an address for 10 s (429). A download of the largest tier is about 300 files; the
// app waits 10 s after a 429 and asks again, at most 3 times for a file (BUSY_TRIES,
// crates/ryn-host/src/downloads.rs).
new cloudflare.Ruleset("downloads-rate-limit", {
    zoneId,
    name: "Rate limiting rules of readwyn.com",
    kind: "zone",
    phase: "http_ratelimit",
    rules: [{
        description: "The materials of the 3D library, the accent icons, and the fonts: 100 requests in 10 s for each address",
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
