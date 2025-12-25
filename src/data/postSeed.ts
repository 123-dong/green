import { PostData } from "../components/Post";

export const postSeed: PostData[] = [
  {
    id: "1",
    content: "Ngắn.",
    media_url: "https://picsum.photos/800/300?1", // ảnh thấp
    nickname: "Ada",
    avatar: "https://i.pravatar.cc/100?img=1",
    created_at: "1h",
  },
  {
    id: "2",
    content:
      "Text cơ bản, độ dài vừa đủ để test line-clamp mà không làm card quá cao.",
    media_url: "https://picsum.photos/600/800?2", // ảnh dọc vừa
    nickname: "Alan",
    avatar: "https://i.pravatar.cc/100?img=2",
    created_at: "2h",
  },
  {
    id: "3",
    content:
      "Text rất dài. Rất rất dài. Dài đến mức nếu layout xử lý sai thì masonry sẽ trông giống grid giả. Đây là đoạn text dùng để test chiều cao card bị đội lên bởi content chứ không phải bởi ảnh.",
    media_url: "https://picsum.photos/500/500?3", // gần vuông
    nickname: "Edsger",
    avatar: "https://i.pravatar.cc/100?img=3",
    created_at: "5h",
  },
  {
    id: "4",
    content: "Không có ảnh, chỉ có chữ.",
    media_url: null,
    nickname: "Grace",
    avatar: "https://i.pravatar.cc/100?img=4",
    created_at: "1d",
  },
  {
    id: "5",
    content:
      "Ảnh cực dọc để test giới hạn chiều cao và gradient overlay có còn đọc được text không.",
    media_url: "https://picsum.photos/400/1200?5", // siêu dọc
    nickname: "Linus",
    avatar: "https://i.pravatar.cc/100?img=5",
    created_at: "2d",
  },
  {
    id: "6",
    content: "Ảnh rất thấp, giống banner ngang.",
    media_url: "https://picsum.photos/1200/300?6", // siêu ngang
    nickname: "Ken",
    avatar: "https://i.pravatar.cc/100?img=6",
    created_at: "3d",
  },
  {
    id: "7",
    content:
      "Text trung bình nhưng ảnh chuẩn 9:16, kiểu cover video hoặc reel.",
    media_url: "https://picsum.photos/720/1280?7", // 9:16
    nickname: "Tim",
    avatar: "https://i.pravatar.cc/100?img=7",
    created_at: "4d",
  },
  {
    id: "8",
    content:
      "Rất nhiều chữ, không có ảnh. Đây là case dễ làm feed bị lệch nhịp thị giác nếu không giới hạn text hoặc spacing hợp lý.",
    media_url: null,
    nickname: "Donald",
    avatar: "https://i.pravatar.cc/100?img=8",
    created_at: "5d",
  },
  {
    id: "9",
    content: "Ảnh vuông, text ngắn.",
    media_url: "https://picsum.photos/600/600?9",
    nickname: "Barbara",
    avatar: "https://i.pravatar.cc/100?img=9",
    created_at: "6d",
  },
];
