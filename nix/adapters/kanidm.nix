{ lib, helpers }:
let
  setting = leaf: [ "services.kanidm.server.settings.${leaf}" ];
in
{
  role = "identity";
  kind = "infra";
  maintainers = [ "kucendro" ];
  enable = [ "services.kanidm.server.enable" ];
  reads = {
    bind = setting "bindaddress";
    ldap = setting "ldapbindaddress";
    origin = setting "origin";
  };

  topology =
    {
      bind,
      ldap,
      origin,
    }:
    let
      listeners = map helpers.url (
        builtins.filter (a: a != null) [
          bind
          ldap
        ]
      );
      public = bind != null && !helpers.loopback (helpers.url bind).host;
    in
    {
      ports = map (l: l.port) listeners;
      names = lib.optional (public && origin != null) (helpers.url origin).host;
    };

  tests = {
    vm = [ "web" ];

    minimum = {
      imports = [ ({ pkgs, ... }: { services.kanidm.package = pkgs.kanidm_1_11; }) ];
      services.kanidm.server.settings = {
        domain = "web";
        tls_chain = "/etc/vm/cert.pem";
        tls_key = "/etc/vm/key.pem";
      };
    };

    probe = {
      bind = "0.0.0.0:8444";
      ldap = "0.0.0.0:3636";
      origin = "https://web:8444";
    };
  };
}
