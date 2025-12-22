import { FunctionComponent } from "preact";
import { useEffect, useState } from "preact/hooks";
import { PostCard } from "../components/Post";
import type { PostData } from "../components/Post";

type RawPost = {
  id: string;
  author_id: string;
  content: string;
  media_url: string;
  created_at: string;
};

function mapRawPost(p: RawPost): PostData {
  return {
    id: p.id,
    content: p.content,
    authorName: p.author_id,
    authorAvtUrl: "",
    imgUrl: p.media_url || null,
    timeAgo: p.created_at,
  };
}

export const Home: FunctionComponent = () => {
  const [posts, setPosts] = useState<PostData[]>([]);

  useEffect(() => {
    fetch("/api/feed", { credentials: "include" })
      .then((r) => r.json())
      .then((data: { posts: RawPost[] }) =>
        setPosts(data.posts.map(mapRawPost))
      )
      .catch(() => setPosts([]));
  }, []);

  return (
    <div className="min-h-screen">
      <div className="max-w-4xl mx-auto p-1">
        <div className="columns-2 md:columns-3 gap-1 [column-fill:_balance]">
          {posts.map((post) => (
            <div key={post.id} className="inline-block w-full align-top">
              <PostCard post={post} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
