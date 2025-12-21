import { FunctionComponent } from "preact";
import { PostCard } from "../components/Post";
import { postSeed } from "../data/postSeed";

export const Home: FunctionComponent = () => {
  return (
    <div className="min-h-screen">
      {/* Container with max-width to keep columns from stretching too wide on desktop */}
      <div className="max-w-4xl mx-auto p-1">
        {/* - columns-2: mobile default 
          - gap-1.5: tight spacing like TikTok/Pinterest
        */}
        <div className="columns-2 md:columns-3 gap-1 [column-fill:_balance]">
          {postSeed.map((post) => (
            /* inline-block is crucial for masonry to prevent item-splitting */
            <div key={post.id} className="inline-block w-full align-top">
              <PostCard post={post} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
