use phclean_platform::Problem;

/// Why an item was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Administrator,
    HomeUnknown,
    NotAFile,
    Link,
    CloudOnly,
    UnclearName,
    NetworkVolume,
    UnknownVolume,
    ReadOnlyVolume,
    /// No move on this volume is safe against overwriting.
    UnsafeVolume,
    System,
    Programs,
    Credentials,
    Profile,
    OtherPerson,
    OwnedByOther,
    PhClean,
    Trash,
    Personal,
    Project,
    /// Settings, databases or parts of an app. Only a cleaning rule knows what is safe there.
    AppData,
    OutsideRule,
    RuleTooWide,
    /// Its class is RESTRICTED or PROTECTED.
    Class,
    NotForDeletion,
    SensitiveName,
    LayoutUnknown,
    Running(String),
    RunningUnknown,
    Recent,
    InUse,
    Changed,
    Problem(Problem),
}

impl Reason {
    /// The code for the journal and the interface.
    pub fn code(&self) -> &'static str {
        match self {
            Reason::Changed => "CHANGED",
            Reason::Link => "LINK",
            Reason::CloudOnly => "CLOUD_ONLY",
            Reason::UnclearName => "INVALID_PATH",
            Reason::InUse | Reason::Running(_) => "IN_USE",
            Reason::Problem(p) => p.code(),
            _ => "REFUSED",
        }
    }
}

impl From<Problem> for Reason {
    fn from(p: Problem) -> Reason {
        match p {
            Problem::Link => Reason::Link,
            Problem::Changed => Reason::Changed,
            Problem::CloudOnly => Reason::CloudOnly,
            Problem::InUse => Reason::InUse,
            Problem::InvalidName => Reason::UnclearName,
            other => Reason::Problem(other),
        }
    }
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Reason::Administrator => "PhClean runs with administrator rights and only looks",
            Reason::HomeUnknown => "PhClean could not find out what to protect",
            Reason::NotAFile => "only regular files can be removed",
            Reason::Link => "a link is in the way, and PhClean follows no links",
            Reason::CloudOnly => "the content is only in the cloud",
            Reason::UnclearName => "the name cannot be used safely",
            Reason::NetworkVolume => "it is on a network volume",
            Reason::UnknownVolume => "the kind of volume is unknown",
            Reason::ReadOnlyVolume => "the volume is read-only",
            Reason::UnsafeVolume => "this kind of volume offers no safe move",
            Reason::System => "it belongs to the system",
            Reason::Programs => "it belongs to an installed program",
            Reason::Credentials => "it is in a place for passwords or keys",
            Reason::Profile => "it is in a browser or mail profile",
            Reason::OtherPerson => "it is in another person's folder",
            Reason::OwnedByOther => "it belongs to another user",
            Reason::PhClean => "it belongs to PhClean",
            Reason::Trash => "it is in the Trash already",
            Reason::Personal => "it is in a personal folder",
            Reason::Project => "it is part of a project",
            Reason::AppData => "an app keeps its data here",
            Reason::OutsideRule => "it is outside the place of its rule",
            Reason::RuleTooWide => "the rule covers a protected place",
            Reason::Class => "items of this class are not removed",
            Reason::NotForDeletion => "it can only go to the Trash",
            Reason::SensitiveName => "a file with personal data has this name",
            Reason::LayoutUnknown => "the folder does not look as expected",
            Reason::Running(name) => return write!(f, "{name} is running"),
            Reason::RunningUnknown => "PhClean could not see which programs run",
            Reason::Recent => "it was used recently",
            Reason::InUse => "a program is using it",
            Reason::Changed => "it has changed since the scan",
            Reason::Problem(p) => return p.fmt(f),
        })
    }
}
