import { PostData } from "../components/Post";

export const postSeed: PostData[] = [
  {
    id: "1",
    content: "Ngắn.",
    imgUrl: "https://picsum.photos/800/300?1", // ảnh thấp
    authorName: "Ada",
    authorAvtUrl: "https://i.pravatar.cc/100?img=1",
    timeAgo: "1h",
  },
  {
    id: "2",
    content:
      "Text cơ bản, độ dài vừa đủ để test line-clamp mà không làm card quá cao.",
    imgUrl: "https://picsum.photos/600/800?2", // ảnh dọc vừa
    authorName: "Alan",
    authorAvtUrl: "https://i.pravatar.cc/100?img=2",
    timeAgo: "2h",
  },
  {
    id: "3",
    content:
      "Text rất dài. Rất rất dài. Dài đến mức nếu layout xử lý sai thì masonry sẽ trông giống grid giả. Đây là đoạn text dùng để test chiều cao card bị đội lên bởi content chứ không phải bởi ảnh.",
    imgUrl: "https://picsum.photos/500/500?3", // gần vuông
    authorName: "Edsger",
    authorAvtUrl: "https://i.pravatar.cc/100?img=3",
    timeAgo: "5h",
  },
  {
    id: "4",
    content: "Không có ảnh, chỉ có chữ.",
    imgUrl: null,
    authorName: "Grace",
    authorAvtUrl: "https://i.pravatar.cc/100?img=4",
    timeAgo: "1d",
  },
  {
    id: "5",
    content:
      "Ảnh cực dọc để test giới hạn chiều cao và gradient overlay có còn đọc được text không.",
    imgUrl: "https://picsum.photos/400/1200?5", // siêu dọc
    authorName: "Linus",
    authorAvtUrl: "https://i.pravatar.cc/100?img=5",
    timeAgo: "2d",
  },
  {
    id: "6",
    content: "Ảnh rất thấp, giống banner ngang.",
    imgUrl: "https://picsum.photos/1200/300?6", // siêu ngang
    authorName: "Ken",
    authorAvtUrl: "https://i.pravatar.cc/100?img=6",
    timeAgo: "3d",
  },
  {
    id: "7",
    content:
      "Text trung bình nhưng ảnh chuẩn 9:16, kiểu cover video hoặc reel.",
    imgUrl: "https://picsum.photos/720/1280?7", // 9:16
    authorName: "Tim",
    authorAvtUrl: "https://i.pravatar.cc/100?img=7",
    timeAgo: "4d",
  },
  {
    id: "8",
    content:
      "Rất nhiều chữ, không có ảnh. Đây là case dễ làm feed bị lệch nhịp thị giác nếu không giới hạn text hoặc spacing hợp lý.",
    imgUrl: null,
    authorName: "Donald",
    authorAvtUrl: "https://i.pravatar.cc/100?img=8",
    timeAgo: "5d",
  },
  {
    id: "9",
    content: "Ảnh vuông, text ngắn.",
    imgUrl: "https://picsum.photos/600/600?9",
    authorName: "Barbara",
    authorAvtUrl: "https://i.pravatar.cc/100?img=9",
    timeAgo: "6d",
  },
];
