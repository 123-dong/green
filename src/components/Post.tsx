import { FunctionComponent } from "preact";
import { Heart } from "lucide-preact";

export interface PostData {
  id: string;
  authorName: string;
  authorAvtUrl: string;
  content: string;
  imgUrl?: string | null;
  timeAgo: string;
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
  const hasImage = !!(post.imgUrl && post.imgUrl.trim() !== "");

  // Logic: Show overlay only if we have an image and aren't forced into 'context' mode
  const showOverlay = viewMode === "full" || (viewMode === "auto" && hasImage);

  return (
    <article
      className={`
        relative overflow-hidden rounded-xl break-inside-avoid mb-2 w-full
        ${
          showOverlay
            ? "bg-gray-200"
            : "bg-white border border-gray-100 shadow-sm p-4"
        }
        ${className}
      `}
    >
      {/* 1. MEDIA LAYER (Only if image exists and we aren't in text-only mode) */}
      {showOverlay && hasImage && (
        <>
          <img
            src={post.imgUrl!}
            alt=""
            className="w-full min-h-[12rem] max-h-[28rem] object-cover block"
            loading="lazy"
            decoding="async"
          />
          {/* Main Gradient Scrim - Only exists on images */}
          <div
            className="absolute inset-0 bg-gradient-to-t from-black/90 via-transparent to-transparent pointer-events-none"
            aria-hidden="true"
          />
        </>
      )}

      {/* 2. CONTENT LAYER */}
      <div className={showOverlay ? "" : "flex flex-col h-full"}>
        {/* Post Content (Text) */}
        <div
          className={
            showOverlay
              ? "absolute bottom-12 left-0 right-0 px-3 pointer-events-none"
              : "mb-4"
          }
        >
          <p
            className={`
              leading-snug font-medium
              ${
                showOverlay
                  ? "text-[13px] text-white line-clamp-2 drop-shadow-sm"
                  : "text-[14px] text-gray-800"
              }
            `}
          >
            {post.content}
          </p>
        </div>

        {/* Footer: Author & Action */}
        <footer
          className={`
            flex items-center justify-between
            ${
              showOverlay
                ? "absolute bottom-3 left-0 right-0 px-3"
                : "pt-3 border-t border-gray-50 mt-auto"
            }
          `}
        >
          <div className="flex items-center gap-2 overflow-hidden mr-2">
            {/* Avatar */}
            <div
              className={`
                flex-shrink-0 rounded-full overflow-hidden border
                ${
                  showOverlay
                    ? "w-5 h-5 border-white/20"
                    : "w-6 h-6 border-gray-100"
                }
              `}
            >
              <img
                src={post.authorAvtUrl}
                alt={post.authorName}
                className="w-full h-full object-cover"
                loading="lazy"
              />
            </div>

            {/* Meta Labels */}
            <div className="flex items-center gap-1.5 min-w-0">
              <span
                className={`
                  text-[11px] font-bold truncate
                  ${showOverlay ? "text-white" : "text-gray-900"}
                `}
              >
                {post.authorName}
              </span>
              <span
                className={`
                  text-[10px] whitespace-nowrap flex-shrink-0
                  ${showOverlay ? "text-white/80" : "text-gray-400"}
                `}
              >
                {showOverlay && <span className="mr-1 opacity-70">•</span>}
                {post.timeAgo}
              </span>
            </div>
          </div>

          {/* Heart Icon */}
          <button
            type="button"
            className="flex-shrink-0 focus:outline-none active:scale-95 transition-transform"
            aria-label="Like"
          >
            <Heart
              className={`w-4 h-4 ${
                showOverlay ? "text-white" : "text-gray-300"
              }`}
              strokeWidth={2.5}
            />
          </button>
        </footer>
      </div>
    </article>
  );
};
