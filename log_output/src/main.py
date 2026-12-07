import random
import string
from datetime import datetime, timezone
import time

RANDOM_STRING = ''.join(random.choice(string.ascii_letters + string.digits) for _ in range(32))

def create_timestamp_log():
    timestamp = time.time()
    readable = datetime.fromtimestamp(timestamp, tz=timezone.utc)
    log = f"{readable}: {RANDOM_STRING}"
    return log

    
def print_logs():
    try:
        while True:        
            log = create_timestamp_log()
            print(log, flush=True)
            time.sleep(5)
    except KeyboardInterrupt:
        print("\nInterrupted with ^C by user")

if __name__ == "__main__":
    print_logs()

