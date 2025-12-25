import { FunctionComponent } from "preact";
import { useEffect, useState } from "preact/hooks";
import { PostCard, type PostData } from "../components/Post";

export const Home: FunctionComponent = () => {
  const [posts, setPosts] = useState<PostData[]>([]);

  useEffect(() => {
    (async () => {
      try {
        const r = await fetch("/api/feed", { credentials: "include" });
        const data: PostData[] = await r.json();
        setPosts(data);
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
