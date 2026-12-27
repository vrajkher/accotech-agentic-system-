"""Rebuild an ephemeral Oxigraph store from one authenticated profile response."""

import json
import os
from pathlib import Path
from urllib.parse import quote
from urllib.request import ProxyHandler, Request, build_opener

from pyoxigraph import RdfFormat, Store
from pyshacl import validate
from rdflib import RDF, XSD, Graph, Literal, Namespace, URIRef

ROOT = Path(__file__).parent
A = Namespace("urn:accotech:v1:")
TRACE = """PREFIX a: <urn:accotech:v1:>
SELECT ?entry ?amount ?currency ?source WHERE {
 ?entry a:source ?source ; a:amount ?amount ; a:currency ?currency .
}"""


def project(snapshot):
    profile = snapshot["profile"]
    graph = Graph()
    base = "urn:scope:" + ":".join(
        quote(profile[k], safe="") for k in ("client", "company", "period")
    )
    for ref, value, source in snapshot["ledger"]:
        entry = URIRef(base + ":entry:" + quote(ref, safe=""))
        graph.add((entry, RDF.type, A.LedgerEntry))
        graph.add((entry, A.amount, Literal(value, datatype=XSD.decimal)))
        graph.add((entry, A.currency, Literal(profile["currency"])))
        graph.add((entry, A.status, Literal("proposed")))
        if source:
            doc = URIRef(base + ":row:" + quote(source, safe=""))
            graph.add((doc, RDF.type, A.Source))
            graph.add((entry, A.source, doc))
    ok, _, report = validate(graph, shacl_graph=str(ROOT / "constraints.ttl"))
    if not ok:
        raise ValueError(report)
    store = Store()
    store.load(graph.serialize(format="nt"), format=RdfFormat.N_TRIPLES)
    store.load(path=ROOT / "v1.ttl", format=RdfFormat.TURTLE)
    return store


TRACE_DOCUMENTS = """PREFIX a: <urn:accotech:v1:>
SELECT ?doc ?number ?party ?amount ?currency ?hash ?location WHERE {
 ?doc a:number ?number ; a:issuer ?party ; a:total ?money ; a:source ?source .
 ?money a:amount ?amount ; a:currency ?currency .
 ?source a:field "total" ; a:fileHash ?hash ; a:location ?location .
}"""


def add_document(store, scope, digest, payload):
    """Accept an approved graph fetched from the scoped service."""
    graph = Graph().parse(data=payload, format="nt")
    prefix = "urn:accotech:scope:" + scope + ":"
    bases = (prefix + digest + ":", prefix + "vendor:")
    for subject, predicate, obj in graph:
        if not str(subject).startswith(bases) or (
            isinstance(obj, URIRef)
            and not (
                str(obj).startswith(bases)
                or (
                    predicate == RDF.type
                    and obj
                    in (A.Invoice, A.Receipt, A.Source, A.Vendor, A.DocumentAmount)
                )
            )
        ):
            raise ValueError("foreign document reference")
    if set(graph.objects(None, A.fileHash)) != {Literal(digest)}:
        raise ValueError("wrong source file")
    ok, _, report = validate(graph, shacl_graph=str(ROOT / "documents.ttl"))
    if not ok:
        raise ValueError(report)
    store.load(graph.serialize(format="nt"), format=RdfFormat.N_TRIPLES)


if __name__ == "__main__":
    scope = os.environ["ACCOTECH_SCOPE"]
    headers = {
        "X-Scope": scope,
        "Authorization": "Bearer " + os.environ["ACCOTECH_TOKEN"],
    }

    def get(path):
        request = Request("http://127.0.0.1:7331/v1/" + path, headers=headers)
        with build_opener(ProxyHandler({})).open(request, timeout=5) as response:
            return response.read()

    store = project(json.loads(get("profile")))
    for file in json.loads(get("documents")):
        if file["state"] == "approved":
            digest = file["id"]
            add_document(store, scope, digest, get("documents/" + digest + "/graph"))
    for query in (TRACE, TRACE_DOCUMENTS):
        for row in store.query(query):
            print(row)
