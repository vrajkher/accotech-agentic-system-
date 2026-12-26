"""Rebuild an ephemeral Oxigraph store from one authenticated profile response."""

import json
import os
from pathlib import Path
from urllib.request import Request, build_opener, ProxyHandler
from urllib.parse import quote
from pyoxigraph import Store, RdfFormat
from pyshacl import validate
from rdflib import Namespace, Graph, RDF, Literal, XSD, URIRef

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


if __name__ == "__main__":
    request = Request(
        "http://127.0.0.1:7331/v1/profile",
        headers={
            "X-Scope": os.environ["ACCOTECH_SCOPE"],
            "Authorization": "Bearer " + os.environ["ACCOTECH_TOKEN"],
        },
    )
    with build_opener(ProxyHandler({})).open(request, timeout=5) as response:
        for row in project(json.load(response)).query(TRACE):
            print(row)
