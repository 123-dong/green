import { FunctionComponent } from "preact";
import { useEffect, useState } from "preact/hooks";
import { PostCard, type PostData } from "../components/Post";

type RawPost = {
  id: string;
  author_name: string;
  content: string;
  media?: string | null;
  created_at: string;
};

export function timeAgo(iso: string): string {
  const sec = Math.floor((Date.now() - Date.parse(iso)) / 1000);
  if (sec < 60) return "just now";
  if (sec < 3600) return `${Math.floor(sec / 60)}m ago`;
  if (sec < 86400) return `${Math.floor(sec / 3600)}h ago`;
  return `${Math.floor(sec / 86400)}d ago`;
}

const mapRawPost = (p: RawPost): PostData => ({
  id: p.id,
  content: p.content,
  authorName: p.author_name,
  authorAvtUrl: "",
  imgUrl: p.media ?? null,
  timeAgo: timeAgo(p.created_at),
});

export const Home: FunctionComponent = () => {
  const [posts, setPosts] = useState<PostData[]>([]);

  useEffect(() => {
    (async () => {
      try {
        const r = await fetch("/api/feed", { credentials: "include" });
        const data: RawPost[] = await r.json();
        setPosts(data.map(mapRawPost));
      } catch {
        setPosts([]);
      }
    })();
  }, []);

  return (
    <div className="min-h-screen">
      <div className="max-w-4xl mx-auto p-1">
        <div className="columns-2 md:columns-3 gap-1 [column-fill:_balance]">
          {posts.map((p) => (
            <div key={p.id} className="inline-block w-full align-top">
              <PostCard post={p} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
