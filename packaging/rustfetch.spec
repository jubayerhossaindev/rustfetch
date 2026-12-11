Name:           rustfetch
Version:        0.1.0
Release:        1%{?dist}
Summary:        Fast, small and safe system information tool in the spirit of fastfetch
License:        MIT
URL:            https://github.com/jubayerhossaindev/rustfetch
Source0:        %{name}-%{version}-src.tar.gz
Source1:        rustfetch
ExclusiveArch:  x86_64 aarch64

%description
rustfetch is a fastfetch-style system information tool written in Rust.
It prints an ASCII logo beside OS, hardware and desktop details, and
can emit machine-readable JSON for scripts. Static binary, libc-free,
no network access at runtime.

%prep
%autosetup

%build
# A target-specific, prebuilt static musl binary is supplied as Source1.

%install
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_mandir}/man1
mkdir -p %{buildroot}%{_datadir}/bash-completion/completions
mkdir -p %{buildroot}%{_datadir}/zsh/vendor-completions
mkdir -p %{buildroot}%{_datadir}/fish/vendor_completions.d
mkdir -p %{buildroot}%{_docdir}/%{name}/third-party-licenses
mkdir -p %{buildroot}%{_datadir}/%{name}/logos

install -m 0755 %{SOURCE1} %{buildroot}%{_bindir}/rustfetch
gzip -9n -c man/rustfetch.1 > %{buildroot}%{_mandir}/man1/rustfetch.1.gz
install -m 0644 completions/rustfetch.bash %{buildroot}%{_datadir}/bash-completion/completions/rustfetch
install -m 0644 completions/_rustfetch %{buildroot}%{_datadir}/zsh/vendor-completions/_rustfetch
install -m 0644 completions/rustfetch.fish %{buildroot}%{_datadir}/fish/vendor_completions.d/rustfetch.fish
install -m 0644 README.md %{buildroot}%{_docdir}/%{name}/README
install -m 0644 LICENSE %{buildroot}%{_docdir}/%{name}/LICENSE
install -m 0644 NOTICE %{buildroot}%{_docdir}/%{name}/NOTICE
install -m 0644 THIRD_PARTY_LICENSES/FASTFETCH-MIT.txt %{buildroot}%{_docdir}/%{name}/third-party-licenses/FASTFETCH-MIT.txt
gzip -9n -c CHANGELOG.md > %{buildroot}%{_docdir}/%{name}/CHANGELOG.gz
bash scripts/install-logos.sh %{buildroot}%{_datadir}/%{name}/logos

%files
%{_bindir}/rustfetch
%{_mandir}/man1/rustfetch.1.gz
%{_datadir}/bash-completion/completions/rustfetch
%{_datadir}/zsh/vendor-completions/_rustfetch
%{_datadir}/fish/vendor_completions.d/rustfetch.fish
%{_docdir}/%{name}/README
%{_docdir}/%{name}/LICENSE
%{_docdir}/%{name}/NOTICE
%{_docdir}/%{name}/CHANGELOG.gz
%{_docdir}/%{name}/third-party-licenses/FASTFETCH-MIT.txt
%{_datadir}/%{name}/logos/

%changelog
* Fri Dec 11 2026 Jubayer Hossain <jubayerhossain@users.noreply.github.com> - 0.1.0-1
- Package the static binary and complete vendored ASCII logo collection
