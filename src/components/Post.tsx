import { FunctionComponent } from "preact";
import { Heart } from "lucide-preact";

export interface PostData {
  id: string;
  authorName: string;
  authorAvtUrl: string;
  content: string;
  imgUrl: string;
  timeAgo: string;
}

export const PostCard: FunctionComponent<{ post: PostData }> = ({ post }) => {
  return (
    /* Removed 'group' and any 'hover:' classes */
    <div className="relative overflow-hidden rounded-lg break-inside-avoid mb-2 w-full">
      {/* - min-h: stops short images from disappearing 
        - max-h: stops long images from taking over the feed
        - object-cover: crops the image to fit the container without distortion
      */}
      <img
        src={post.imgUrl}
        alt={post.content}
        className="w-full min-h-[20vh] max-h-[40vh] object-cover block"
        loading="lazy"
      />

      {/* GRADIENT OVERLAY - Fixed position for legibility */}
      <div className="absolute inset-0 bg-gradient-to-t from-black/80 via-transparent to-transparent pointer-events-none" />

      {/* TEXT CONTENT */}
      <div className="absolute bottom-10 left-0 right-0 px-2 pointer-events-none">
        <p className="line-clamp-2 text-[13px] leading-snug text-white font-medium drop-shadow-sm">
          {post.content}
        </p>
      </div>

      {/* FOOTER ACTIONS */}
      <div className="absolute bottom-2 left-0 right-0 flex items-center justify-between px-2">
        <div className="flex items-center gap-1 overflow-hidden">
          <div className="w-5 h-5 flex-shrink-0 rounded-full overflow-hidden border border-white/30">
            <img
              src={post.authorAvtUrl}
              alt=""
              className="w-full h-full object-cover"
            />
          </div>
          <span className="text-[11px] text-white font-semibold truncate">
            {post.authorName}
          </span>
        </div>

        {/* Heart is now static or controlled by an 'active' state instead of hover */}
        <Heart className="w-4 h-4 text-white" />
      </div>
    </div>
  );
};
