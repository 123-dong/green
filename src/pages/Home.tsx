import { FunctionComponent } from "preact";
import { PostCard } from "../components/Post";
import { postSeed } from "../data/postSeed";

export const Home: FunctionComponent = () => {
  return (
    <div className="min-h-screen">
      <div className="max-w-4xl mx-auto p-1">
        <div className="columns-2 md:columns-3 gap-1 [column-fill:_balance]">
          {postSeed.map((post) => (
            <div key={post.id} className="inline-block w-full align-top">
              <PostCard post={post} />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
