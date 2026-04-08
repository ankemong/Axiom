// 简化的 utils - 替代 Onyx 的 @opal/icons 和 @opal/types
import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";
import { 
  FileText, 
  FileCode, 
  Image as ImageIcon, 
  ChartPie,
  ChevronDown,
  Send,
  Settings,
  Plus,
  X,
  Menu,
  Search,
  User,
  LogOut,
  Moon,
  Sun,
  Copy,
  Check,
  Edit,
  Trash,
  MessageSquare,
  Bot,
  Sparkles,
  FolderOpen,
  File,
  Home,
  Shield,
  Key,
  Globe,
  Database,
  Server,
  Cpu,
  Lock,
  Unlock,
  Eye,
  EyeOff,
  Download,
  Upload,
  ExternalLink,
  RefreshCw,
  Loader2,
  AlertCircle,
  CheckCircle,
  Info,
  XCircle,
  ChevronRight,
  ChevronLeft,
  MoreHorizontal,
  MoreVertical,
  Filter,
  SortAsc,
  SortDesc,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  ArrowDown,
  Bold,
  Italic,
  Code,
  Link,
  List,
  ListOrdered,
  Quote,
  Heading1,
  Heading2,
  Heading3,
  type LucideProps,
} from "lucide-react";

// 类型定义
interface IconProps extends LucideProps {
  // Lucide icons already have className, size, etc.
}

// 图标导出 - 使用 lucide-react 替代 @opal/icons
export const SvgFileText = (props: IconProps) => <FileText {...props} />;
export const SvgFileCode = (props: IconProps) => <FileCode {...props} />;
export const SvgImage = (props: IconProps) => <ImageIcon {...props} />;
export const SvgFileChartPie = (props: IconProps) => <ChartPie {...props} />;
export const SvgChevronDown = (props: IconProps) => <ChevronDown {...props} />;
export const SvgSend = (props: IconProps) => <Send {...props} />;
export const SvgSettings = (props: IconProps) => <Settings {...props} />;
export const SvgPlus = (props: IconProps) => <Plus {...props} />;
export const SvgX = (props: IconProps) => <X {...props} />;
export const SvgMenu = (props: IconProps) => <Menu {...props} />;
export const SvgSearch = (props: IconProps) => <Search {...props} />;
export const SvgUser = (props: IconProps) => <User {...props} />;
export const SvgLogOut = (props: IconProps) => <LogOut {...props} />;
export const SvgMoon = (props: IconProps) => <Moon {...props} />;
export const SvgSun = (props: IconProps) => <Sun {...props} />;
export const SvgCopy = (props: IconProps) => <Copy {...props} />;
export const SvgCheck = (props: IconProps) => <Check {...props} />;
export const SvgEdit = (props: IconProps) => <Edit {...props} />;
export const SvgTrash = (props: IconProps) => <Trash {...props} />;
export const SvgMessageSquare = (props: IconProps) => <MessageSquare {...props} />;
export const SvgBot = (props: IconProps) => <Bot {...props} />;
export const SvgSparkles = (props: IconProps) => <Sparkles {...props} />;
export const SvgFolderOpen = (props: IconProps) => <FolderOpen {...props} />;
export const SvgFile = (props: IconProps) => <File {...props} />;
export const SvgHome = (props: IconProps) => <Home {...props} />;
export const SvgShield = (props: IconProps) => <Shield {...props} />;
export const SvgKey = (props: IconProps) => <Key {...props} />;
export const SvgGlobe = (props: IconProps) => <Globe {...props} />;
export const SvgDatabase = (props: IconProps) => <Database {...props} />;
export const SvgServer = (props: IconProps) => <Server {...props} />;
export const SvgCpu = (props: IconProps) => <Cpu {...props} />;
export const SvgLock = (props: IconProps) => <Lock {...props} />;
export const SvgUnlock = (props: IconProps) => <Unlock {...props} />;
export const SvgEye = (props: IconProps) => <Eye {...props} />;
export const SvgEyeOff = (props: IconProps) => <EyeOff {...props} />;
export const SvgDownload = (props: IconProps) => <Download {...props} />;
export const SvgUpload = (props: IconProps) => <Upload {...props} />;
export const SvgExternalLink = (props: IconProps) => <ExternalLink {...props} />;
export const SvgRefreshCw = (props: IconProps) => <RefreshCw {...props} />;
export const SvgLoader2 = (props: IconProps) => <Loader2 {...props} />;
export const SvgAlertCircle = (props: IconProps) => <AlertCircle {...props} />;
export const SvgCheckCircle = (props: IconProps) => <CheckCircle {...props} />;
export const SvgInfo = (props: IconProps) => <Info {...props} />;
export const SvgXCircle = (props: IconProps) => <XCircle {...props} />;
export const SvgChevronRight = (props: IconProps) => <ChevronRight {...props} />;
export const SvgChevronLeft = (props: IconProps) => <ChevronLeft {...props} />;
export const SvgMoreHorizontal = (props: IconProps) => <MoreHorizontal {...props} />;
export const SvgMoreVertical = (props: IconProps) => <MoreVertical {...props} />;
export const SvgFilter = (props: IconProps) => <Filter {...props} />;
export const SvgSortAsc = (props: IconProps) => <SortAsc {...props} />;
export const SvgSortDesc = (props: IconProps) => <SortDesc {...props} />;
export const SvgArrowLeft = (props: IconProps) => <ArrowLeft {...props} />;
export const SvgArrowRight = (props: IconProps) => <ArrowRight {...props} />;
export const SvgArrowUp = (props: IconProps) => <ArrowUp {...props} />;
export const SvgArrowDown = (props: IconProps) => <ArrowDown {...props} />;
export const SvgBold = (props: IconProps) => <Bold {...props} />;
export const SvgItalic = (props: IconProps) => <Italic {...props} />;
export const SvgCode = (props: IconProps) => <Code {...props} />;
export const SvgLink = (props: IconProps) => <Link {...props} />;
export const SvgList = (props: IconProps) => <List {...props} />;
export const SvgListOrdered = (props: IconProps) => <ListOrdered {...props} />;
export const SvgQuote = (props: IconProps) => <Quote {...props} />;
export const SvgHeading1 = (props: IconProps) => <Heading1 {...props} />;
export const SvgHeading2 = (props: IconProps) => <Heading2 {...props} />;
export const SvgHeading3 = (props: IconProps) => <Heading3 {...props} />;

// 重新导出所有图标
export * from "lucide-react";

// 工具函数
const URI_SCHEME_REGEX = /^[a-zA-Z][a-zA-Z\d+.-]*:/;
const BARE_EMAIL_REGEX = /^[^\s@/]+@[^\s@/:]+\.[^\s@/:]+$/;

export const INTERACTIVE_SELECTOR =
  "a, button, input, textarea, select, label, [role='button'], [tabindex]:not([tabindex='-1']), [contenteditable]:not([contenteditable='false'])";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export const truncateString = (str: string, maxLength: number) => {
  return str.length > maxLength ? str.slice(0, maxLength - 1) + "..." : str;
};

export function ensureHrefProtocol(
  href: string | undefined
): string | undefined {
  if (!href) return href;
  const trimmedHref = href.trim();
  if (!trimmedHref) return href;

  const needsProtocol =
    !URI_SCHEME_REGEX.test(trimmedHref) &&
    !trimmedHref.startsWith("/") &&
    !trimmedHref.startsWith("#");
  if (!needsProtocol) {
    return trimmedHref;
  }

  if (BARE_EMAIL_REGEX.test(trimmedHref)) {
    return `mailto:${trimmedHref}`;
  }

  return `https://${trimmedHref}`;
}
