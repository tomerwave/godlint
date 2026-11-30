HOSTS = {"staging": "db.staging.internal"}
ENVIRONMENT = 'PRODUCTION'


def describe():
    """Points at staging when run locally."""
    # 'staging' in a comment is not reported
    return "staging-ready"
