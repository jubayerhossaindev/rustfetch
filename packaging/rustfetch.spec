Name:           rustfetch
Version:        0.1.0
Release:        1%{?dist}
Summary:        Fast, small and safe system information tool in the spirit of fastfetch
License:        MIT
URL:            https://github.com/jubayerhossain/rustfetch
Source0:        %{name}-%{version}-src.tar.gz
BuildArch:      x86_64
ExclusiveArch:  x86_64 aarch64

%description
rustfetch is a fastfetch-style system information tool written in Rust.
It prints an ASCII logo beside OS, hardware and desktop details, and
can emit machine-readable JSON for scripts. Static binary, libc-free,
no network access at runtime.

%prep
%autosetup

%build
# Binary is prebuilt; no compilation needed in the RPM build.
# The static musl binary is shipped directly.

%install
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_mandir}/man1
mkdir -p %{buildroot}%{_datadir}/bash-completion/completions
mkdir -p %{buildroot}%{_datadir}/zsh/vendor-completions
mkdir -p %{buildroot}%{_datadir}/fish/vendor_completions.d
mkdir -p %{buildroot}%{_docdir}/%{name}
mkdir -p %{buildroot}%{_datadir}/%{name}/logos

install -m 0755 rustfetch %{buildroot}%{_bindir}/rustfetch
gzip -9n -c man/rustfetch.1 > %{buildroot}%{_mandir}/man1/rustfetch.1.gz
install -m 0644 completions/rustfetch.bash %{buildroot}%{_datadir}/bash-completion/completions/rustfetch
install -m 0644 completions/_rustfetch %{buildroot}%{_datadir}/zsh/vendor-completions/_rustfetch
install -m 0644 completions/rustfetch.fish %{buildroot}%{_datadir}/fish/vendor_completions.d/rustfetch.fish
install -m 0644 README.md %{buildroot}%{_docdir}/%{name}/README
install -m 0644 LICENSE %{buildroot}%{_docdir}/%{name}/LICENSE
gzip -9n -c CHANGELOG.md > %{buildroot}%{_docdir}/%{name}/CHANGELOG.gz

# Install logo ascii files
for f in src/logo/ascii/*.txt; do
    install -m 0644 "$f" %{buildroot}%{_datadir}/%{name}/logos/
done

%files
%doc README.md LICENSE CHANGELOG.md
%{_bindir}/rustfetch
%{_mandir}/man1/rustfetch.1.gz*
%{_datadir}/bash-completion/completions/rustfetch
%{_datadir}/zsh/vendor-completions/_rustfetch
%{_datadir}/fish/vendor_completions.d/rustfetch.fish
%{_docdir}/%{name}/README
%{_docdir}/%{name}/LICENSE
%{_docdir}/%{name}/CHANGELOG.gz*
%{_datadir}/%{name}/logos/*.txt

%changelog
* Fri Dec 11 2026 Jubayer Hossain <jubayerhossain@users.noreply.github.com> - 0.1.0-1
- Initial RPM package
