import { FunctionComponent } from "preact";
import { Heart } from "lucide-preact";

export interface PostData {
  id: string;
  nickname: string;
  avatar: string;
  content: string;
  media_url?: string | null;
  created_at: string;
}

function timeAgo(iso: string): string {
  const sec = Math.floor((Date.now() - Date.parse(iso)) / 1000);
  if (sec < 60) return "just now";
  if (sec < 3600) return `${Math.floor(sec / 60)}m ago`;
  if (sec < 86400) return `${Math.floor(sec / 3600)}h ago`;
  return `${Math.floor(sec / 86400)}d ago`;
}

interface PostCardProps {
  post: PostData;
  viewMode?: "full" | "context" | "auto";
  className?: string;
}

export const PostCard: FunctionComponent<PostCardProps> = ({
  post,
  viewMode = "auto",
  className = "",
}) => {
  const hasImage = Boolean(post.media_url?.trim());
  const showOverlay = viewMode === "full" || (viewMode === "auto" && hasImage);

  const cardClass = `
    relative overflow-hidden rounded-xl break-inside-avoid mb-2 w-full
    ${
      showOverlay
        ? "bg-gray-200"
        : "bg-white border border-gray-100 shadow-sm p-4"
    }
    ${className}
  `;

  return (
    <article className={cardClass}>
      {showOverlay && hasImage && (
        <>
          <img
            src={post.media_url!}
            alt=""
            className="w-full min-h-[12rem] max-h-[28rem] object-cover block"
            loading="lazy"
            decoding="async"
          />
          <div
            className="absolute inset-0 bg-gradient-to-t from-black/90 via-transparent to-transparent pointer-events-none"
            aria-hidden
          />
        </>
      )}

      <div className={showOverlay ? "" : "flex flex-col h-full"}>
        <div
          className={
            showOverlay
              ? "absolute bottom-12 left-0 right-0 px-3 pointer-events-none"
              : "mb-4"
          }
        >
          <p
            className={
              showOverlay
                ? "text-[13px] text-white line-clamp-2 drop-shadow-sm leading-snug font-medium"
                : "text-[14px] text-gray-800 leading-snug font-medium"
            }
          >
            {post.content}
          </p>
        </div>

        <footer
          className={
            showOverlay
              ? "absolute bottom-3 left-0 right-0 px-3 flex items-center justify-between"
              : "pt-3 border-t border-gray-50 mt-auto flex items-center justify-between"
          }
        >
          <div className="flex items-center gap-2 overflow-hidden mr-2">
            <div
              className={
                showOverlay
                  ? "w-5 h-5 rounded-full overflow-hidden border border-white/20"
                  : "w-6 h-6 rounded-full overflow-hidden border border-gray-100"
              }
            >
              <img
                src={post.avatar}
                alt={post.nickname}
                className="w-full h-full object-cover"
                loading="lazy"
              />
            </div>

            <div className="flex items-center gap-1.5 min-w-0">
              <span
                className={
                  showOverlay
                    ? "text-[11px] font-bold truncate text-white"
                    : "text-[11px] font-bold truncate text-gray-900"
                }
              >
                {post.nickname}
              </span>
              <span
                className={
                  showOverlay
                    ? "text-[10px] whitespace-nowrap text-white/80"
                    : "text-[10px] whitespace-nowrap text-gray-400"
                }
              >
                {showOverlay && <span className="mr-1 opacity-70">•</span>}
                {timeAgo(post.created_at)}
              </span>
            </div>
          </div>

          <button
            type="button"
            aria-label="Like"
            className="flex-shrink-0 focus:outline-none active:scale-95 transition-transform"
          >
            <Heart
              className={
                showOverlay ? "w-4 h-4 text-white" : "w-4 h-4 text-gray-300"
              }
              strokeWidth={2.5}
            />
          </button>
        </footer>
      </div>
    </article>
  );
};
