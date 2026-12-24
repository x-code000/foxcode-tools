#!/usr/bin/env python3
"""
Originality Checker: mathematical definitions and research ideas
===============================================================

Searches four public scholarly databases:
    1. OEIS
    2. arXiv
    3. Semantic Scholar
    4. Crossref

Uses only the Python standard library.

USAGE
-----

Basic search:
    python originality_checker.py \
        --definition "Count distinct sums of symmetric prime pairs" \
        --keywords "prime numbers, symmetric sums, additive number theory"

With sequence terms:
    python originality_checker.py \
        --definition "Number of distinct symmetric prime pair sums" \
        --keywords "prime, additive combinatorics" \
        --terms "1,1,2,2,3,4,5,7,9"

Save report:
    python originality_checker.py \
        --definition "Your mathematical definition" \
        --keywords "keyword1, keyword2" \
        --terms "1,2,3,5,8,13" \
        --output originality_report.md

Optional Semantic Scholar API key:
    Linux/macOS:
        export S2_API_KEY="your_api_key"

    Windows PowerShell:
        $env:S2_API_KEY="your_api_key"

Optional parameters:
    --limit 10
    --timeout 20
    --output report.md
    --no-sequence-search

Scoring:
    40% textual TF-IDF-style cosine similarity
    25% keyword overlap
    25% sequence-term similarity (when terms supplied)
    10% title relevance

When sequence terms are absent, weights are automatically
redistributed across the textual components.

IMPORTANT:
    Scores are heuristic similarity estimates, not probabilities
    of plagiarism or mathematical novelty. Search results are
    limited by each provider's API and indexing coverage.
"""

import argparse
import concurrent.futures
import datetime
import json
import math
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET

from collections import Counter
from dataclasses import dataclass
from typing import Optional


# ============================================================
# CONFIGURATION
# ============================================================

USER_AGENT = "OriginalityChecker/1.0 (academic research screening)"

DEFAULT_TIMEOUT = 20
DEFAULT_LIMIT = 10
MAX_QUERY_LENGTH = 400

STOP_WORDS = {
    "a", "an", "and", "are", "as", "at", "be", "by",
    "for", "from", "in", "into", "is", "it", "of",
    "on", "or", "that", "the", "their", "this", "to",
    "using", "with", "we", "which", "can", "each",
    "number", "numbers", "sequence", "sequences",
    "study", "based", "new", "method", "approach"
}

WEIGHTS_WITH_TERMS = {
    "text": 0.40,
    "keywords": 0.25,
    "sequence": 0.25,
    "title": 0.10,
}

WEIGHTS_WITHOUT_TERMS = {
    "text": 0.55,
    "keywords": 0.30,
    "title": 0.15,
}


# ============================================================
# DATA STRUCTURE
# ============================================================

@dataclass
class Result:
    source: str
    title: str
    url: str
    date: str = ""
    abstract: str = ""
    identifier: str = ""
    terms: str = ""
    query: str = ""

    text_score: float = 0.0
    keyword_score: float = 0.0
    sequence_score: float = 0.0
    title_score: float = 0.0
    final_score: float = 0.0

    def searchable_text(self):
        return " ".join([
            self.title,
            self.abstract,
            self.terms
        ])


# ============================================================
# TEXT PROCESSING
# ============================================================

def normalize_text(text):
    """Normalize text for comparison."""
    text = str(text or "").lower()
    text = re.sub(r"[^a-z0-9]+", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def tokenize(text):
    """Extract meaningful tokens."""
    words = normalize_text(text).split()

    return [
        word for word in words
        if len(word) > 1 and word not in STOP_WORDS
    ]


def token_counter(text):
    return Counter(tokenize(text))


def cosine_similarity(text_a, text_b):
    """
    Compute cosine similarity using term-frequency vectors.

    This is a simple bag-of-words similarity metric.
    It does not understand mathematical equivalence.
    """
    a = token_counter(text_a)
    b = token_counter(text_b)

    if not a or not b:
        return 0.0

    common = set(a) & set(b)

    dot = sum(a[k] * b[k] for k in common)

    norm_a = math.sqrt(sum(v * v for v in a.values()))
    norm_b = math.sqrt(sum(v * v for v in b.values()))

    if not norm_a or not norm_b:
        return 0.0

    return dot / (norm_a * norm_b)


def keyword_similarity(keywords, candidate):
    """Weighted Jaccard-style keyword overlap."""
    target = set(tokenize(keywords))
    found = set(tokenize(candidate))

    if not target:
        return 0.0

    return len(target & found) / len(target)


def title_similarity(definition, keywords, title):
    """Compare candidate title against the submitted idea."""
    reference = definition + " " + keywords
    return cosine_similarity(reference, title)


def parse_terms(text):
    """Convert comma/space-separated sequence terms to strings."""
    if not text:
        return []

    return [
        x.strip()
        for x in re.split(r"[,;\s]+", text)
        if x.strip()
    ]


def sequence_similarity(reference, candidate):
    """
    Compare numerical sequence terms.

    Uses:
      - ordered matching subsequences
      - exact positional matching
      - set overlap

    The method is intentionally conservative about different
    sequence offsets and does not claim mathematical equivalence.
    """
    if not reference or not candidate:
        return 0.0

    ref = reference[:30]
    cand = candidate[:100]

    if not ref or not cand:
        return 0.0

    # Exact consecutive occurrence.
    if len(cand) >= len(ref):
        for i in range(len(cand) - len(ref) + 1):
            if cand[i:i + len(ref)] == ref:
                return 1.0

    # Ordered subsequence matching.
    position = 0
    matched = 0

    for value in cand:
        if position < len(ref) and value == ref[position]:
            matched += 1
            position += 1

    ordered_score = matched / len(ref)

    # Set-based overlap.
    set_score = len(set(ref) & set(cand)) / len(set(ref))

    # Positional matching for equally indexed terms.
    positional_count = min(len(ref), len(cand))

    positional_score = 0.0

    if positional_count:
        positional_score = sum(
            ref[i] == cand[i]
            for i in range(positional_count)
        ) / len(ref)

    return min(
        1.0,
        0.50 * ordered_score +
        0.30 * positional_score +
        0.20 * set_score
    )


# ============================================================
# HTTP CLIENT
# ============================================================

class APIClient:
    def __init__(self, timeout=DEFAULT_TIMEOUT):
        self.timeout = timeout

    def get_json(self, url, params=None, headers=None):
        return self.get(url, params, headers, "json")

    def get_xml(self, url, params=None, headers=None):
        return self.get(url, params, headers, "xml")

    def get(self, url, params=None, headers=None, response_type="json"):
        if params:
            separator = "&" if "?" in url else "?"
            url += separator + urllib.parse.urlencode(params)

        request_headers = {
            "User-Agent": USER_AGENT,
            "Accept": (
                "application/json"
                if response_type == "json"
                else "application/atom+xml, application/xml"
            ),
        }

        if headers:
            request_headers.update(headers)

        request = urllib.request.Request(
            url,
            headers=request_headers
        )

        try:
            with urllib.request.urlopen(
                request,
                timeout=self.timeout
            ) as response:

                raw = response.read(8_000_000)

                if response_type == "json":
                    return json.loads(raw.decode("utf-8"))

                return ET.fromstring(raw)

        except urllib.error.HTTPError as exc:
            raise RuntimeError(
                f"HTTP {exc.code}: {exc.reason}"
            ) from exc

        except urllib.error.URLError as exc:
            raise RuntimeError(
                f"Network error: {exc.reason}"
            ) from exc

        except TimeoutError as exc:
            raise RuntimeError("Request timed out") from exc

        except json.JSONDecodeError as exc:
            raise RuntimeError("Invalid JSON response") from exc

        except ET.ParseError as exc:
            raise RuntimeError("Invalid XML response") from exc


# ============================================================
# OEIS SEARCH
# ============================================================

def search_oeis(client, definition, keywords, terms, limit):
    """
    Search OEIS JSON endpoint.

    OEIS supports numeric and textual searches through fmt=json.
    """
    query = ""

    if terms:
        query = ",".join(terms[:20])

    else:
        query = " ".join(tokenize(
            definition + " " + keywords
        )[:10])

    if not query:
        return []

    data = client.get_json(
        "https://oeis.org/search",
        params={
            "q": query,
            "fmt": "json",
            "start": 0,
        }
    )

    results = []

    if isinstance(data, list):
        items = data
    elif isinstance(data, dict):
        items = data.get("results") or []
    else:
        items = []

    for item in items[:limit]:
        number = item.get("number", "")
        identifier = f"A{int(number):06d}" if number else ""

        results.append(Result(
            source="OEIS",
            title=item.get("name", "Untitled sequence"),
            url=(
                f"https://oeis.org/{identifier}"
                if identifier
                else "https://oeis.org"
            ),
            date=str(item.get("created", "")),
            abstract=item.get("name", ""),
            identifier=identifier,
            terms=str(item.get("data", "")),
            query=query
        ))

    return results


# ============================================================
# ARXIV SEARCH
# ============================================================

def search_arxiv(client, definition, keywords, terms, limit):
    """
    Search arXiv using its Atom API.
    """
    query = " ".join(tokenize(
        definition + " " + keywords
    )[:12])

    if not query:
        return []

    root = client.get_xml(
        "https://export.arxiv.org/api/query",
        params={
            "search_query": f"cat:math.* AND all:{query}",
            "start": 0,
            "max_results": limit,
            "sortBy": "relevance",
            "sortOrder": "descending",
        }
    )

    namespace = {
        "atom": "http://www.w3.org/2005/Atom"
    }

    results = []

    for entry in root.findall("atom:entry", namespace):
        title = entry.findtext(
            "atom:title", default="", namespaces=namespace
        ).strip()

        abstract = entry.findtext(
            "atom:summary", default="", namespaces=namespace
        ).strip()

        published = entry.findtext(
            "atom:published", default="", namespaces=namespace
        )

        identifier = entry.findtext(
            "atom:id", default="", namespaces=namespace
        )

        link = identifier

        for link_element in entry.findall(
            "atom:link", namespace
        ):
            if link_element.get("rel") == "alternate":
                link = link_element.get("href", identifier)
                break

        results.append(Result(
            source="arXiv",
            title=title,
            url=link,
            date=published[:10],
            abstract=abstract,
            identifier=identifier,
            query=query
        ))

    return results


# ============================================================
# SEMANTIC SCHOLAR SEARCH
# ============================================================

def search_semantic_scholar(
    client, definition, keywords, terms, limit
):
    """
    Search Semantic Scholar Academic Graph API.

    An API key is optional but can improve access reliability.
    """
    query = " ".join(tokenize(
        definition + " " + keywords
    )[:12])

    if not query:
        return []

    headers = {}

    api_key = os.environ.get("S2_API_KEY")

    if api_key:
        headers["x-api-key"] = api_key

    data = client.get_json(
        "https://api.semanticscholar.org/graph/v1/paper/search",
        params={
            "query": query,
            "limit": min(limit, 100),
            "fieldsOfStudy": "Mathematics",
            "fields": (
                "title,abstract,year,publicationDate,"
                "url,externalIds"
            ),
        },
        headers=headers
    )

    results = []

    for item in data.get("data", []):
        title = item.get("title", "")

        abstract = item.get("abstract") or ""

        paper_id = item.get("paperId", "")

        url = item.get("url") or (
            f"https://www.semanticscholar.org/paper/{paper_id}"
        )

        date = (
            item.get("publicationDate")
            or str(item.get("year", ""))
        )

        results.append(Result(
            source="Semantic Scholar",
            title=title,
            url=url,
            date=date,
            abstract=abstract,
            identifier=paper_id,
            query=query
        ))

    return results


# ============================================================
# CROSSREF SEARCH
# ============================================================

def search_crossref(
    client, definition, keywords, terms, limit
):
    """
    Search Crossref works endpoint.
    """
    query = " ".join(tokenize(
        definition + " " + keywords
    )[:12])

    if not query:
        return []

    data = client.get_json(
        "https://api.crossref.org/works",
        params={
            "query.bibliographic": query,
            "rows": limit,
            "select": (
                "DOI,title,author,abstract,published,"
                "created,URL,type"
            ),
        }
    )

    results = []

    items = (
        data.get("message", {})
        .get("items", [])
    )

    for item in items:
        titles = item.get("title", [])

        title = titles[0] if titles else "Untitled"

        doi = item.get("DOI", "")

        url = (
            f"https://doi.org/{doi}"
            if doi
            else item.get("URL", "https://crossref.org")
        )

        published = (
            item.get("published", {})
            .get("date-parts", [[]])
        )

        date = ""

        if published and published[0]:
            date = "-".join(
                str(x) for x in published[0]
            )

        if not date:
            created = (
                item.get("created", {})
                .get("date-parts", [[]])
            )

            if created and created[0]:
                date = "-".join(
                    str(x) for x in created[0]
                )

        abstract = item.get("abstract", "")

        # Crossref abstracts sometimes contain HTML/XML tags.
        abstract = re.sub(
            r"<[^>]+>", " ", abstract
        )

        results.append(Result(
            source="Crossref",
            title=title,
            url=url,
            date=date,
            abstract=abstract,
            identifier=doi,
            query=query
        ))

    return results


# ============================================================
# DEDUPLICATION
# ============================================================

def deduplicate(results):
    """
    Remove duplicate publications using DOI, normalized title,
    and arXiv identifiers where available.
    """
    unique = {}
    output = []

    for result in results:
        doi_match = re.search(
            r"10\.\d{4,9}/\S+",
            result.identifier or result.url,
            re.I
        )

        if doi_match:
            key = "doi:" + doi_match.group(0).lower()

        elif result.source == "arXiv" and result.identifier:
            key = "arxiv:" + result.identifier.rstrip("/").lower()

        else:
            key = "title:" + normalize_text(result.title)

        if not key or key == "title:":
            key = (
                result.source + ":" +
                result.url
            ).lower()

        if key in unique:
            existing = unique[key]

            # Merge source labels for records of the same work.
            if result.source not in existing.source.split(", "):
                existing.source += ", " + result.source

            # Preserve richer metadata.
            if len(result.abstract) > len(existing.abstract):
                existing.abstract = result.abstract

            if not existing.date and result.date:
                existing.date = result.date

            continue

        unique[key] = result
        output.append(result)

    return output


# ============================================================
# SCORING ENGINE
# ============================================================

def score_results(results, definition, keywords, terms):
    reference = definition + " " + keywords

    weights = (
        WEIGHTS_WITH_TERMS
        if terms
        else WEIGHTS_WITHOUT_TERMS
    )

    for result in results:
        candidate_text = result.searchable_text()

        result.text_score = cosine_similarity(
            reference,
            candidate_text
        )

        result.keyword_score = keyword_similarity(
            keywords,
            candidate_text
        )

        result.title_score = title_similarity(
            definition,
            keywords,
            result.title
        )

        if terms:
            candidate_terms = parse_terms(result.terms)

            result.sequence_score = sequence_similarity(
                terms,
                candidate_terms
            )

        result.final_score = (
            weights["text"] * result.text_score +
            weights["keywords"] * result.keyword_score +
            weights["title"] * result.title_score
        )

        if terms:
            result.final_score += (
                weights["sequence"] *
                result.sequence_score
            )

    return sorted(
        results,
        key=lambda x: x.final_score,
        reverse=True
    )


# ============================================================
# REPORT GENERATION
# ============================================================

def markdown_escape(text):
    """Escape basic Markdown table characters."""
    text = str(text or "")
    return (
        text.replace("|", "\\|")
        .replace("\n", " ")
        .replace("\r", " ")
    )


def score_label(score):
    if score >= 0.75:
        return "Very high similarity"

    if score >= 0.55:
        return "High similarity"

    if score >= 0.35:
        return "Moderate similarity"

    if score >= 0.15:
        return "Low similarity"

    return "Very low similarity"


def generate_report(
    definition,
    keywords,
    terms,
    results,
    errors,
    limit
):
    now = datetime.datetime.now(
        datetime.timezone.utc
    ).strftime("%Y-%m-%d %H:%M UTC")

    lines = []

    lines.append("# Mathematical Originality Screening Report")
    lines.append("")
    lines.append(f"**Generated:** {now}")
    lines.append("")
    lines.append("## 1. Submitted Research Idea")
    lines.append("")
    lines.append("### Definition")
    lines.append("")
    lines.append(definition)
    lines.append("")
    lines.append("### Keywords")
    lines.append("")
    lines.append(keywords or "Not provided")
    lines.append("")

    if terms:
        lines.append("### Submitted Sequence Terms")
        lines.append("")
        lines.append("`" + ", ".join(terms) + "`")
        lines.append("")

    lines.append("## 2. Search Summary")
    lines.append("")

    source_counts = Counter()

    for result in results:
        for source in result.source.split(", "):
            source_counts[source] += 1

    for source in [
        "OEIS",
        "arXiv",
        "Semantic Scholar",
        "Crossref"
    ]:
        lines.append(
            f"- **{source}:** "
            f"{source_counts.get(source, 0)} result(s)"
        )

    lines.append("")
    lines.append(f"**Unique results:** {len(results)}")
    lines.append(f"**Maximum requested results per API:** {limit}")
    lines.append("")

    lines.append("## 3. Closest Matches")
    lines.append("")

    if not results:
        lines.append(
            "No results were retrieved. This does not establish "
            "that the idea is original."
        )
        lines.append("")

    for index, result in enumerate(results, start=1):
        lines.append(
            f"### {index}. {markdown_escape(result.title)}"
        )

        lines.append("")

        lines.append(
            f"- **Similarity score:** "
            f"{result.final_score * 100:.1f}/100"
        )

        lines.append(
            f"- **Assessment:** "
            f"{score_label(result.final_score)}"
        )

        lines.append(
            f"- **Source:** {markdown_escape(result.source)}"
        )

        if result.identifier:
            lines.append(
                f"- **Identifier:** "
                f"{markdown_escape(result.identifier)}"
            )

        if result.date:
            lines.append(
                f"- **Date:** {markdown_escape(result.date)}"
            )

        lines.append(f"- **Link:** {result.url}")
        lines.append("")

        lines.append("**Similarity components:**")
        lines.append("")

        lines.append(
            f"- Text similarity: {result.text_score * 100:.1f}%"
        )

        lines.append(
            f"- Keyword overlap: {result.keyword_score * 100:.1f}%"
        )

        if terms:
            lines.append(
                f"- Sequence similarity: "
                f"{result.sequence_score * 100:.1f}%"
            )

        lines.append(
            f"- Title relevance: {result.title_score * 100:.1f}%"
        )

        if result.abstract:
            abstract = re.sub(
                r"\s+", " ", result.abstract
            ).strip()

            if len(abstract) > 1200:
                abstract = abstract[:1200] + "..."

            lines.append("")
            lines.append("**Abstract / Description:**")
            lines.append("")
            lines.append(abstract)

        lines.append("")
        lines.append("---")
        lines.append("")

    lines.append("## 4. Interpretation")
    lines.append("")

    if results:
        best = results[0]

        lines.append(
            f"The highest-ranked result is "
            f"**{markdown_escape(best.title)}**, "
            f"with a heuristic score of "
            f"**{best.final_score * 100:.1f}%**."
        )

        lines.append("")

        if best.final_score >= 0.75:
            lines.append(
                "This result warrants detailed examination. "
                "Check whether the mathematical definitions, "
                "not just the terminology, are equivalent."
            )

        elif best.final_score >= 0.45:
            lines.append(
                "There are potentially related results. "
                "Investigate their definitions, formulas, "
                "and underlying mathematical structures."
            )

        else:
            lines.append(
                "No strong textual match was identified in "
                "the retrieved records. This is not evidence "
                "that the idea is mathematically new."
            )

    else:
        lines.append("There are no matches to interpret.")

    lines.append("")
    lines.append("## 5. Important Limitations")
    lines.append("")

    limitations = [
        "Search engines return only indexed and retrievable records.",
        "A mathematical definition may be equivalent to an earlier "
        "definition despite different terminology.",
        "Textual similarity does not establish mathematical equivalence.",
        "Sequence similarity can be affected by offsets, signs, "
        "transformations, and omitted initial terms.",
        "OEIS matching does not establish that a sequence's "
        "underlying definition or proof is original.",
        "The APIs may return incomplete abstracts, metadata, "
        "or publication dates.",
        "The scoring model is heuristic and is not a calibrated "
        "probability of originality.",
        "A serious novelty assessment requires checking original "
        "papers, formulas, proofs, references, and known transforms."
    ]

    for item in limitations:
        lines.append("- " + item)

    lines.append("")
    lines.append("## 6. Search Errors")
    lines.append("")

    if errors:
        for source, error in errors.items():
            lines.append(
                f"- **{source}:** {markdown_escape(error)}"
            )
    else:
        lines.append("No API errors reported.")

    lines.append("")
    lines.append("## 7. Recommended Next Steps")
    lines.append("")

    next_steps = [
        "Open the three to five highest-ranked results.",
        "Compare formal definitions rather than titles alone.",
        "Check whether the same object has a different name or indexing.",
        "Search mathematical transformations and equivalent formulas.",
        "For sequences, verify offsets and compute additional terms.",
        "Search citations and references in the closest papers.",
        "Record the precise differences between prior work and the proposed idea."
    ]

    for step in next_steps:
        lines.append("- " + step)

    lines.append("")
    lines.append(
        "*This report is an automated preliminary screening, "
        "not a guarantee of originality or a plagiarism determination.*"
    )

    return "\n".join(lines)


# ============================================================
# MAIN SEARCH ORCHESTRATOR
# ============================================================

def run_search(
    definition,
    keywords,
    terms,
    limit=DEFAULT_LIMIT,
    timeout=DEFAULT_TIMEOUT,
    enable_sequence_search=True
):
    client = APIClient(timeout=timeout)

    jobs = {
        "OEIS": lambda: search_oeis(
            client,
            definition,
            keywords,
            terms if enable_sequence_search else [],
            limit
        ),
        "arXiv": lambda: search_arxiv(
            client, definition, keywords, terms, limit
        ),
        "Semantic Scholar": lambda: search_semantic_scholar(
            client, definition, keywords, terms, limit
        ),
        "Crossref": lambda: search_crossref(
            client, definition, keywords, terms, limit
        ),
    }

    all_results = []
    errors = {}

    print("\nStarting originality search...\n")

    # A modest number of concurrent requests.
    # Each provider is queried once.
    with concurrent.futures.ThreadPoolExecutor(
        max_workers=4
    ) as executor:

        future_map = {
            executor.submit(job): source
            for source, job in jobs.items()
        }

        for future in concurrent.futures.as_completed(future_map):
            source = future_map[future]

            try:
                found = future.result()

                all_results.extend(found)

                print(
                    f"[OK] {source}: "
                    f"{len(found)} result(s)"
                )

            except Exception as exc:
                errors[source] = str(exc)

                print(
                    f"[ERROR] {source}: {exc}",
                    file=sys.stderr
                )

    all_results = deduplicate(all_results)

    all_results = score_results(
        all_results,
        definition,
        keywords,
        terms
    )

    return all_results, errors


# ============================================================
# COMMAND-LINE INTERFACE
# ============================================================

def build_parser():
    parser = argparse.ArgumentParser(
        description=(
            "Screen mathematical definitions and sequences "
            "for potentially related prior research."
        ),
        formatter_class=argparse.ArgumentDefaultsHelpFormatter
    )

    parser.add_argument(
        "--definition",
        required=True,
        help="Formal or descriptive mathematical definition."
    )

    parser.add_argument(
        "--keywords",
        default="",
        help="Comma-separated research keywords."
    )

    parser.add_argument(
        "--terms",
        default="",
        help="Optional sequence terms separated by commas."
    )

    parser.add_argument(
        "--limit",
        type=int,
        default=DEFAULT_LIMIT,
        help="Maximum results requested per provider."
    )

    parser.add_argument(
        "--timeout",
        type=int,
        default=DEFAULT_TIMEOUT,
        help="HTTP request timeout in seconds."
    )

    parser.add_argument(
        "--output",
        default="originality_report.md",
        help="Markdown report filename."
    )

    parser.add_argument(
        "--no-sequence-search",
        action="store_true",
        help="Disable OEIS sequence-term searching."
    )

    return parser


def main():
    parser = build_parser()
    args = parser.parse_args()

    definition = args.definition.strip()
    keywords = args.keywords.strip()
    terms = parse_terms(args.terms)

    if not definition:
        parser.error("Definition cannot be empty.")

    if len(definition) > 10000:
        parser.error("Definition is too long (maximum 10000 characters).")

    if len(keywords) > 3000:
        parser.error("Keywords are too long.")

    if args.limit < 1 or args.limit > 100:
        parser.error("--limit must be between 1 and 100.")

    if args.timeout < 1 or args.timeout > 120:
        parser.error("--timeout must be between 1 and 120.")

    if len(terms) > 100:
        parser.error("A maximum of 100 sequence terms is supported.")

    print("=" * 65)
    print("MATHEMATICAL ORIGINALITY CHECKER")
    print("=" * 65)

    print("\nDefinition:")
    print(definition)

    print("\nKeywords:")
    print(keywords or "(none)")

    print("\nSequence terms:")
    print(", ".join(terms) if terms else "(none)")

    start_time = time.time()

    results, errors = run_search(
        definition=definition,
        keywords=keywords,
        terms=terms,
        limit=args.limit,
        timeout=args.timeout,
        enable_sequence_search=not args.no_sequence_search
    )

    report = generate_report(
        definition=definition,
        keywords=keywords,
        terms=terms,
        results=results,
        errors=errors,
        limit=args.limit
    )

    try:
        with open(
            args.output,
            "w",
            encoding="utf-8"
        ) as file:
            file.write(report)

    except OSError as exc:
        print(
            f"\nCould not write report: {exc}",
            file=sys.stderr
        )
        return 1

    elapsed = time.time() - start_time

    print("\n" + "=" * 65)
    print("SEARCH COMPLETED")
    print("=" * 65)

    print(f"\nUnique results: {len(results)}")

    print(f"Elapsed time: {elapsed:.2f} seconds")

    print(f"Report saved to: {os.path.abspath(args.output)}")

    if results:
        print("\nTOP 5 MATCHES:\n")

        for index, result in enumerate(results[:5], start=1):
            print(
                f"{index}. {result.title}\n"
                f"   Source: {result.source}\n"
                f"   Score: {result.final_score * 100:.1f}%\n"
                f"   URL: {result.url}\n"
            )

    if errors:
        print(
            f"\nWarning: {len(errors)} provider(s) "
            "could not be searched."
        )

    print("Done.")

    return 0


if __name__ == "__main__":
    sys.exit(main())
