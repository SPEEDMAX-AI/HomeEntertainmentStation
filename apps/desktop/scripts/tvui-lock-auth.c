/*
 * tvui-lock-auth - PAM check backing the Relay TV lock screen.
 *
 * The lock screen reuses the operating system's account: it shows the session
 * user and asks for that account's password, and the actual check goes through
 * PAM so changing the password, adding pam_faillock or plugging in another PAM
 * module keeps working. The PAM service name is "relay-tv-lock", which includes
 * system-login just like SDDM does.
 *
 * Protocol: reads "<username>\n<password>\n" from stdin - never argv or the
 * environment, so the password cannot be read out of ps or /proc/pid/environ - and
 * exits 0 on success, 1 when the credentials are rejected, 3 when pam_faillock
 * has the account locked out (stderr: "account locked: ..."), 2 on usage/PAM
 * setup errors. It has to be setuid root because pam_unix reads /etc/shadow.
 *
 * Install (Arch VM):
 *   gcc -O2 -Wall -Wextra -o /usr/local/libexec/tvui-lock-auth apps/desktop/scripts/tvui-lock-auth.c -lpam
 *   sudo chown root:root /usr/local/libexec/tvui-lock-auth
 *   sudo chmod 4755 /usr/local/libexec/tvui-lock-auth
 *   /etc/pam.d/relay-tv-lock:
 *     #%%PAM-1.0
 *     auth     include   system-login
 *     account  include   system-login
 */
#include <security/pam_appl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

struct credentials {
    const char *user;
    const char *password;
    /* First PAM_ERROR_MSG/TEXT_INFO line; pam_faillock puts its lockout text here. */
    char message[512];
};

static int converse(int num_msg, const struct pam_message **msg,
                    struct pam_response **resp, void *data) {
    struct credentials *creds = data;
    struct pam_response *reply = calloc((size_t)num_msg, sizeof(*reply));
    if (!reply) {
        return PAM_BUF_ERR;
    }
    for (int i = 0; i < num_msg; i++) {
        const char *answer = NULL;
        switch (msg[i]->msg_style) {
        case PAM_PROMPT_ECHO_OFF:
            answer = creds->password;
            break;
        case PAM_PROMPT_ECHO_ON:
            answer = creds->user;
            break;
        case PAM_ERROR_MSG:
        case PAM_TEXT_INFO:
            /* PAM chatter goes to stderr so the caller can show it if it cares. */
            if (msg[i]->msg) {
                fprintf(stderr, "%s\n", msg[i]->msg);
                if (creds->message[0] == '\0') {
                    snprintf(creds->message, sizeof creds->message, "%s", msg[i]->msg);
                    creds->message[strcspn(creds->message, "\n")] = '\0';
                }
            }
            continue;
        default:
            free(reply);
            return PAM_CONV_ERR;
        }
        reply[i].resp = strdup(answer ? answer : "");
        if (!reply[i].resp) {
            free(reply);
            return PAM_BUF_ERR;
        }
    }
    *resp = reply;
    return PAM_SUCCESS;
}

static void strip_newline(char *line) {
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r')) {
        line[--len] = '\0';
    }
}

int main(void) {
    char user[256];
    char password[1024];
    if (!fgets(user, sizeof user, stdin) || !fgets(password, sizeof password, stdin)) {
        fprintf(stderr, "usage: send username then password on stdin\n");
        return 2;
    }
    strip_newline(user);
    strip_newline(password);
    if (user[0] == '\0') {
        fprintf(stderr, "empty username\n");
        return 2;
    }

    struct credentials creds = { user, password, "" };
    struct pam_conv conv = { converse, &creds };
    pam_handle_t *pamh = NULL;
    int rc = pam_start("relay-tv-lock", user, &conv, &pamh);
    if (rc != PAM_SUCCESS) {
        fprintf(stderr, "pam_start: %s\n", pam_strerror(pamh, rc));
        memset(password, 0, sizeof password);
        return 2;
    }
    rc = pam_authenticate(pamh, 0);
    if (rc == PAM_SUCCESS) {
        rc = pam_acct_mgmt(pamh, 0);
    }
    int ok = rc == PAM_SUCCESS;
    int locked = !ok && strstr(creds.message, "locked") != NULL;
    if (!ok) {
        fprintf(stderr, "auth failed: %s\n", pam_strerror(pamh, rc));
    }
    pam_end(pamh, rc);
    memset(password, 0, sizeof password);
    if (!ok) {
        /* Slow down scripted guessing even when PAM has no pam_faildelay. */
        sleep(1);
        if (locked) {
            fprintf(stderr, "account locked: %s\n", creds.message);
            return 3;
        }
        return 1;
    }
    return 0;
}
